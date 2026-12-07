use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::AppCoreError;

/// An API key, without its hash: the raw key is shown once at creation and never stored.
#[derive(Debug, Clone)]
pub struct ApiKey {
    pub id: Uuid,
    pub name: String,
    pub owner: Uuid,
    pub permissions: Vec<rbac::Permissions>,
    pub created_at: DateTime<Utc>,
}

impl TryFrom<database::models::ApiKey> for ApiKey {
    type Error = AppCoreError;

    fn try_from(row: database::models::ApiKey) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            name: row.name,
            owner: row.owner,
            permissions: serde_json::from_value(row.permissions)?,
            created_at: row.created_at,
        })
    }
}
