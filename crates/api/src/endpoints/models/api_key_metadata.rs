use app_core::models::ApiKey;
use serde::Serialize;
use utoipa::{ToResponse, ToSchema};
use uuid::Uuid;

/// An API key as it can be shown again: everything but the secret, which is only
/// sent once, when the key is created.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApiKeyMetadata {
    pub id: Uuid,
    pub name: String,
    pub permissions: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl From<ApiKey> for ApiKeyMetadata {
    fn from(key: ApiKey) -> Self {
        Self {
            id: key.id,
            name: key.name,
            permissions: key.permissions.iter().map(|p| format!("{p:?}")).collect(),
            created_at: key.created_at,
        }
    }
}
