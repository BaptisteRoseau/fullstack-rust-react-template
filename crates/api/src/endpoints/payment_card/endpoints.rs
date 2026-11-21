use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use database::Database;
use payment::PaymentGateway;
use payment::ids::PaymentMethodId;
use tokio::sync::RwLock;

use super::models::{GetCardResponse, PostCardSetupResponse};
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
    models::UserToken,
};

crate::endpoints::macros::declare_tag!(
    "Payment Cards",
    "Save, list and remove the bank cards of the logged in user."
);

/// Start entering a new card. Returns the secret the browser hands to the payment provider,
/// which collects the card itself: the card number never reaches this server.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    post,
    path = "/payment/cards/setup",
    tag = TAG,
    responses(
        (status = CREATED, body = PostCardSetupResponse, description = "Card entry started."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn setup_card(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
) -> Result<(StatusCode, Json<PostCardSetupResponse>), ApiError> {
    let session =
        app_core::payment::begin_card_setup(&db, &payment, user.caller()).await?;
    Ok((
        StatusCode::CREATED,
        Json(PostCardSetupResponse::from(session)),
    ))
}

/// List the saved cards of the logged in user.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/payment/cards",
    tag = TAG,
    responses(
        (status = OK, body = Vec<GetCardResponse>, description = "The saved cards."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn list_cards(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
) -> Result<Json<Vec<GetCardResponse>>, ApiError> {
    let cards = app_core::payment::list_cards(&db, &payment, user.caller()).await?;
    Ok(Json(cards.into_iter().map(GetCardResponse::from).collect()))
}

/// Make a saved card the default one.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    put,
    path = "/payment/cards/{id}/default",
    tag = TAG,
    params(("id" = String, Path, description = "Card ID")),
    responses(
        (status = NO_CONTENT, description = "The card is now the default."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "No such card for this user."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn set_default_card(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let card = PaymentMethodId::parse(&id).map_err(app_core::error::CoreError::from)?;
    app_core::payment::set_default_card(&db, &payment, user.caller(), &card).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a saved card.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    delete,
    path = "/payment/cards/{id}",
    tag = TAG,
    params(("id" = String, Path, description = "Card ID")),
    responses(
        (status = NO_CONTENT, description = "The card was removed."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "No such card for this user."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn remove_card(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let card = PaymentMethodId::parse(&id).map_err(app_core::error::CoreError::from)?;
    app_core::payment::remove_card(&db, &payment, user.caller(), &card).await?;
    Ok(StatusCode::NO_CONTENT)
}
