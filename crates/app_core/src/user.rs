use authenticator::Caller;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use database::{Database, error::DatabaseError};

use crate::access::ensure_owner;
use crate::error::AppCoreError;
use crate::models::{NewUser, User, UserUpdate};

/// Registers a user from OIDC identity claims (`sub`, `preferred_username`,
/// `given_name`, `family_name`, `email`): creates the row on first login,
/// otherwise re-syncs the identity claims the provider owns.
///
/// The display name is only taken from the provider on creation; afterwards it
/// belongs to the user and is changed through [`update_profile`].
pub async fn register(
    db: &Arc<RwLock<dyn Database>>,
    id: Uuid,
    username: String,
    first_name: String,
    last_name: String,
    email: String,
) -> Result<User, AppCoreError> {
    let row = db
        .write()
        .await
        .register(id, username, first_name, last_name, email)
        .await?;
    User::try_from(row)
}

/// Reads the locally stored profile, or `None` when the user never logged in.
///
/// A caller may only read their own profile; any other answers `NotFound`.
pub async fn read_profile(
    db: &Arc<RwLock<dyn Database>>,
    caller: &Caller,
    id: Uuid,
) -> Result<Option<User>, AppCoreError> {
    ensure_owner(caller, id, id)?;
    let user = db.read().await.read_user(id).await;
    match user {
        Ok(user) => Ok(Some(User::try_from(user)?)),
        Err(e) if matches!(*e, DatabaseError::NotFound(_)) => Ok(None),
        Err(e) => Err(AppCoreError::DatabaseError(e)),
    }
}

/// Changes the display name the user owns, leaving the provider's claims alone.
///
/// A caller may only change their own profile; any other answers `NotFound`.
pub async fn update_profile(
    db: &Arc<RwLock<dyn Database>>,
    caller: &Caller,
    id: Uuid,
    first_name: String,
    last_name: String,
) -> Result<User, AppCoreError> {
    ensure_owner(caller, id, id)?;
    update_user(
        db,
        UserUpdate {
            id,
            first_name: Some(first_name),
            last_name: Some(last_name),
            ..UserUpdate::default()
        },
    )
    .await
}

/// Creates a user row from the given fields.
pub async fn create_user(
    db: &Arc<RwLock<dyn Database>>,
    user: NewUser,
) -> Result<User, AppCoreError> {
    let row = db.write().await.create_user(user.into()).await?;
    User::try_from(row)
}

/// Applies the fields the patch sets. A missing user answers `NotFound`.
pub async fn update_user(
    db: &Arc<RwLock<dyn Database>>,
    user: UserUpdate,
) -> Result<User, AppCoreError> {
    let row = db
        .write()
        .await
        .update_user(user.into())
        .await
        .map_err(|error| AppCoreError::from_database(*error))?;
    User::try_from(row)
}

/// Reads one user. A missing user answers `NotFound`.
pub async fn get_user(
    db: &Arc<RwLock<dyn Database>>,
    id: Uuid,
) -> Result<User, AppCoreError> {
    let row = db
        .read()
        .await
        .read_user(id)
        .await
        .map_err(|error| AppCoreError::from_database(*error))?;
    User::try_from(row)
}

/// Deletes one user. A missing user answers `NotFound`.
pub async fn delete_user(
    db: &Arc<RwLock<dyn Database>>,
    id: Uuid,
) -> Result<(), AppCoreError> {
    let deleted = db.write().await.delete_user(id).await?;
    if !deleted {
        return Err(AppCoreError::NotFound(id.to_string()));
    }
    Ok(())
}
