use app_core::models::User;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToResponse, ToSchema};
use uuid::Uuid;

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

/// The authenticated user's complete profile, as stored locally.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetMeResponse {
    /// The OIDC subject the provider identifies the user by.
    pub id: Uuid,
    /// Login name, owned by the identity provider.
    pub username: String,
    /// Given name, owned by the user and changed through `PATCH /auth/me`.
    pub first_name: String,
    /// Family name, owned by the user and changed through `PATCH /auth/me`.
    pub last_name: String,
    /// Email address, owned by the identity provider.
    pub email: String,
    /// The actions the user is allowed, such as `UploadFile`.
    pub permissions: Vec<String>,
    /// First login, as a Unix timestamp in milliseconds.
    pub created_at: i64,
    /// Last change of the profile, as a Unix timestamp in milliseconds.
    pub updated_at: i64,
}

impl From<User> for GetMeResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            first_name: user.first_name,
            last_name: user.last_name,
            email: user.email,
            permissions: user
                .permissions
                .iter()
                .map(|permission| format!("{permission:?}"))
                .collect(),
            created_at: user.created_at.timestamp_millis(),
            updated_at: user.updated_at.timestamp_millis(),
        }
    }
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
test_utils::tests_file!("_tests/test_models.rs");
