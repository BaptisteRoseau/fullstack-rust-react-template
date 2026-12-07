use crate::endpoints::models::ApiKeyMetadata;
use app_core::models::ApiKey;
use serde::{Deserialize, Serialize};
use utoipa::{ToResponse, ToSchema};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateApiKeyRequest {
    pub name: String,
    pub permissions: Vec<String>,
}

/// A newly created API key: its metadata, plus the secret, sent this once only.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateApiKeyResponse {
    #[serde(flatten)]
    pub metadata: ApiKeyMetadata,
    pub key: String,
}

impl CreateApiKeyResponse {
    pub fn new(raw_key: String, api_key: ApiKey) -> Self {
        Self {
            metadata: ApiKeyMetadata::from(api_key),
            key: raw_key,
        }
    }
}
