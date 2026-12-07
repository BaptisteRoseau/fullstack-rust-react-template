use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::AppCoreError;

/// A user as stored locally: the identity claims synced from the provider, and the
/// display name the user owns.
#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub permissions: Vec<rbac::Permissions>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<database::models::User> for User {
    type Error = AppCoreError;

    fn try_from(row: database::models::User) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            username: row.username,
            first_name: row.first_name,
            last_name: row.last_name,
            email: row.email,
            permissions: serde_json::from_value(row.permissions)?,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}
