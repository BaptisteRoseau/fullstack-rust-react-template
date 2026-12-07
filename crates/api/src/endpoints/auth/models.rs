use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

/// Query parameters for starting the login or registration flow.
#[derive(Debug, Deserialize, ToSchema, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetLoginParams {
    /// Same-origin path to return to after a successful login.
    pub redirect: Option<String>,
}

/// Query parameters Keycloak appends when redirecting to the OAuth callback.
#[derive(Debug, Deserialize, ToSchema, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetCallbackParams {
    /// Authorization code issued by Keycloak.
    pub code: Option<String>,
    /// CSRF state echoed back by Keycloak.
    pub state: Option<String>,
}

/// The profile fields a user may change about themselves.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PatchMeRequest {
    /// The new given name.
    pub first_name: String,
    /// The new family name.
    pub last_name: String,
}
