//! OAuth Backend-for-Frontend endpoints.
//!
//! These are thin HTTP handlers: they call into the [`Authenticator`] trait (which owns
//! the OAuth logic), translate the resulting tokens into httpOnly cookies, and issue the
//! browser redirects. The OAuth dance itself lives in the `authenticator` crate.

use std::sync::Arc;

use authenticator::{Authenticator, LoginScreen, UserInfo};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Json, Redirect},
};
use axum_extra::extract::cookie::CookieJar;
use config::Config;
use tokio::sync::RwLock;

use super::cookies::{REFRESH_COOKIE, clear_token_cookies, set_token_cookies};
use super::models::{GetCallbackParams, GetLoginParams, GetMeResponse, PatchMeRequest};
use super::redirects::frontend_target;
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
    models::UserToken,
};

crate::endpoints::macros::declare_tag!(
    "Authentication",
    "Login, registration, token refresh and logout via OIDC."
);

/// Start the login flow by redirecting the browser to the OIDC provider.
#[utoipa::path(
    get,
    path = "/auth/login",
    tag = TAG,
    params(GetLoginParams),
    responses(
        (status = SEE_OTHER, description = "Redirect to the login page."),
    ),
)]
pub(crate) async fn login(
    State(authenticator): State<Arc<RwLock<dyn Authenticator>>>,
    Query(params): Query<GetLoginParams>,
) -> Result<Redirect, ApiError> {
    let url = authenticator
        .read()
        .await
        .authorize_url(LoginScreen::Login, params.redirect.as_deref())
        .await?;
    Ok(Redirect::to(&url))
}

/// Start the registration flow by redirecting the browser to the OIDC provider.
#[utoipa::path(
    get,
    path = "/auth/register",
    tag = TAG,
    params(GetLoginParams),
    responses(
        (status = SEE_OTHER, description = "Redirect to the login or registration page."),
    ),
)]
pub(crate) async fn register(
    State(authenticator): State<Arc<RwLock<dyn Authenticator>>>,
    Query(params): Query<GetLoginParams>,
) -> Result<Redirect, ApiError> {
    let url = authenticator
        .read()
        .await
        .authorize_url(LoginScreen::Register, params.redirect.as_deref())
        .await?;
    Ok(Redirect::to(&url))
}

/// OAuth callback: exchange the authorization code, set cookies, return to the app.
#[utoipa::path(
    get,
    path = "/auth/callback",
    tag = TAG,
    params(GetCallbackParams),
    responses(
        (status = SEE_OTHER, description = "Tokens stored in httpOnly cookies; redirect to the frontend."),
    ),
)]
pub(crate) async fn callback(
    State(authenticator): State<Arc<RwLock<dyn Authenticator>>>,
    State(database): State<Arc<RwLock<dyn database::Database>>>,
    State(config): State<Arc<Config>>,
    jar: CookieJar,
    Query(params): Query<GetCallbackParams>,
) -> Result<(CookieJar, Redirect), ApiError> {
    let frontend_url = &config.api.frontend_url;
    let (Some(code), Some(state)) = (params.code, params.state) else {
        // No code (e.g. the user cancelled): bounce back to the frontend.
        return Ok((jar, Redirect::to(frontend_url)));
    };

    let session = authenticator
        .read()
        .await
        .exchange_code(&code, &state)
        .await?;

    let info = authenticator
        .read()
        .await
        .userinfo(&session.tokens.access_token)
        .await?;
    register_user(&info, &database).await?;

    let jar = set_token_cookies(jar, &session.tokens, config.api.cookie_secure);
    let target = frontend_target(frontend_url, session.redirect.as_deref());
    Ok((jar, Redirect::to(&target)))
}

/// Silently refresh the access token using the refresh-token cookie.
#[utoipa::path(
    post,
    path = "/auth/refresh",
    tag = TAG,
    responses(
        (status = OK, description = "Access token refreshed; cookies updated."),
        (status = UNAUTHORIZED, description = "No valid refresh token; the user must log in again."),
    ),
)]
pub(crate) async fn refresh(
    State(authenticator): State<Arc<RwLock<dyn Authenticator>>>,
    State(config): State<Arc<Config>>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    let Some(refresh_token) = jar.get(REFRESH_COOKIE).map(|c| c.value().to_string())
    else {
        return Err(ApiError::Unauthorized);
    };

    match authenticator
        .read()
        .await
        .refresh_tokens(&refresh_token)
        .await
    {
        Ok(tokens) => Ok((
            set_token_cookies(jar, &tokens, config.api.cookie_secure),
            StatusCode::OK,
        )),
        Err(_) => Err(ApiError::Unauthorized),
    }
}

/// Revoke the session at the OIDC provider and clear the auth cookies.
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = TAG,
    responses(
        (status = NO_CONTENT, description = "Session revoked and cookies cleared."),
    ),
)]
pub(crate) async fn logout(
    State(authenticator): State<Arc<RwLock<dyn Authenticator>>>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    if let Some(refresh_token) = jar.get(REFRESH_COOKIE).map(|c| c.value().to_string()) {
        let _ = authenticator.read().await.logout(&refresh_token).await;
    }
    Ok((clear_token_cookies(jar), StatusCode::NO_CONTENT))
}

/// Return the current user's complete profile, as stored locally: identity,
/// display name, permissions and timestamps.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/auth/me",
    tag = TAG,
    responses(
        (status = OK, body = GetMeResponse, description = "The authenticated user's profile."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "The caller has no local profile yet."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
    ),
)]
pub(crate) async fn me(
    user: UserToken,
    State(database): State<Arc<RwLock<dyn database::Database>>>,
) -> Result<Json<GetMeResponse>, ApiError> {
    let caller = user.caller();
    let profile = app_core::user::read_profile(&database, caller, caller.id)
        .await?
        .ok_or_else(|| ApiError::NotFound(caller.id.to_string()))?;

    Ok(Json(GetMeResponse::from(profile)))
}

/// Change the display name of the current user. The identity provider keeps
/// owning the email address, so it is not part of the request.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    patch,
    path = "/auth/me",
    tag = TAG,
    request_body = PatchMeRequest,
    responses(
        (status = OK, body = GetMeResponse, description = "The updated profile."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "The caller has no local profile yet."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
    ),
)]
pub(crate) async fn update_me(
    user: UserToken,
    State(database): State<Arc<RwLock<dyn database::Database>>>,
    Json(body): Json<PatchMeRequest>,
) -> Result<Json<GetMeResponse>, ApiError> {
    let caller = user.caller();
    let profile = app_core::user::update_profile(
        &database,
        caller,
        caller.id,
        body.first_name,
        body.last_name,
    )
    .await?;

    Ok(Json(GetMeResponse::from(profile)))
}

/* =======================================================================================
 * IMPLEMENTATION DETAILS
 * ===================================================================================== */

/// Creates or syncs the local user row from Keycloak's userinfo claims.
async fn register_user(
    info: &UserInfo,
    database: &Arc<RwLock<dyn database::Database>>,
) -> Result<(), ApiError> {
    app_core::user::register(
        database,
        info.sub,
        info.preferred_username.clone(),
        info.given_name.clone(),
        info.family_name.clone(),
        info.email.clone(),
    )
    .await?;

    Ok(())
}
