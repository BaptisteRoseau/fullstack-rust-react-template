use app_core::models::User;
use serde::Serialize;
use utoipa::{ToResponse, ToSchema};
use uuid::Uuid;

/// A user's complete, private profile, as stored locally. Only its owner reads it.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UserProfile {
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

impl From<User> for UserProfile {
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

test_utils::tests_file!("_tests/test_user_profile.rs");
