use authenticator::Caller;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use database::{
    Database,
    error::DatabaseError,
    models::{User, UserPatch},
};

use crate::access::ensure_owner;
use crate::error::CoreError;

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
) -> Result<User, CoreError> {
    Ok(db
        .write()
        .await
        .register(id, username, first_name, last_name, email)
        .await?)
}

/// Reads the locally stored profile, or `None` when the user never logged in.
///
/// A caller may only read their own profile; any other answers `NotFound`.
pub async fn read_profile(
    db: &Arc<RwLock<dyn Database>>,
    caller: &Caller,
    id: Uuid,
) -> Result<Option<User>, CoreError> {
    ensure_owner(caller, id, id)?;
    let user = db.read().await.read_user(id).await;
    match user {
        Ok(user) => Ok(Some(user)),
        Err(e) if matches!(*e, DatabaseError::NotFound(_)) => Ok(None),
        Err(e) => Err(CoreError::DatabaseError(e)),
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
) -> Result<User, CoreError> {
    ensure_owner(caller, id, id)?;
    let patch = User::build_patch(id)
        .set_first_name(first_name)
        .set_last_name(last_name);

    db.write()
        .await
        .update_user(patch)
        .await
        .map_err(|error| CoreError::from_database(*error))
}

/// Creates a user row from the given fields.
pub async fn create_user(
    db: &Arc<RwLock<dyn Database>>,
    user: UserPatch,
) -> Result<User, CoreError> {
    Ok(db.write().await.create_user(user).await?)
}

/// Applies the fields the patch sets. A missing user answers `NotFound`.
pub async fn update_user(
    db: &Arc<RwLock<dyn Database>>,
    user: UserPatch,
) -> Result<User, CoreError> {
    db.write()
        .await
        .update_user(user)
        .await
        .map_err(|error| CoreError::from_database(*error))
}

/// Reads one user. A missing user answers `NotFound`.
pub async fn get_user(
    db: &Arc<RwLock<dyn Database>>,
    id: Uuid,
) -> Result<User, CoreError> {
    db.read()
        .await
        .read_user(id)
        .await
        .map_err(|error| CoreError::from_database(*error))
}

/// Deletes one user. A missing user answers `NotFound`.
pub async fn delete_user(
    db: &Arc<RwLock<dyn Database>>,
    id: Uuid,
) -> Result<(), CoreError> {
    let deleted = db.write().await.delete_user(id).await?;
    if !deleted {
        return Err(CoreError::NotFound(id.to_string()));
    }
    Ok(())
}
