use authenticator::Caller;
use std::sync::Arc;
use uuid::Uuid;

use database::{DatabasePool, DatabaseReadWrite, error::DatabaseError};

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
    db: &Arc<dyn DatabasePool>,
    id: Uuid,
    username: String,
    first_name: String,
    last_name: String,
    email: String,
) -> Result<User, AppCoreError> {
    let tx = db.write().await?;
    let row = tx
        .register(id, username, first_name, last_name, email)
        .await?;
    let user = User::try_from(row)?;
    tx.commit().await?;
    Ok(user)
}

/// Reads the locally stored profile, or `None` when the user never logged in.
///
/// A caller may only read their own profile; any other answers `NotFound`.
pub async fn read_profile(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
    id: Uuid,
) -> Result<Option<User>, AppCoreError> {
    ensure_owner(caller, id, id)?;
    let tx = db.read().await?;
    let user = match tx.read_user(id).await {
        Ok(user) => Some(User::try_from(user)?),
        Err(e) if matches!(*e, DatabaseError::NotFound(_)) => None,
        Err(e) => return Err(AppCoreError::DatabaseError(e)),
    };
    tx.commit().await?;
    Ok(user)
}

/// Changes the display name the user owns, leaving the provider's claims alone.
///
/// A caller may only change their own profile; any other answers `NotFound`.
pub async fn update_profile(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
    id: Uuid,
    first_name: String,
    last_name: String,
) -> Result<User, AppCoreError> {
    ensure_owner(caller, id, id)?;
    let tx = db.write().await?;
    let user = apply_update(
        &*tx,
        UserUpdate {
            id,
            first_name: Some(first_name),
            last_name: Some(last_name),
            ..UserUpdate::default()
        },
    )
    .await?;
    tx.commit().await?;
    Ok(user)
}

/// Creates a user row from the given fields.
pub async fn create_user(
    db: &Arc<dyn DatabasePool>,
    user: NewUser,
) -> Result<User, AppCoreError> {
    let tx = db.write().await?;
    let row = tx.create_user(user.into()).await?;
    let user = User::try_from(row)?;
    tx.commit().await?;
    Ok(user)
}

/// Applies the fields the update sets. A missing user answers `NotFound`.
pub async fn update_user(
    db: &Arc<dyn DatabasePool>,
    user: UserUpdate,
) -> Result<User, AppCoreError> {
    let tx = db.write().await?;
    let user = apply_update(&*tx, user).await?;
    tx.commit().await?;
    Ok(user)
}

/// Reads one user. A missing user answers `NotFound`.
pub async fn get_user(
    db: &Arc<dyn DatabasePool>,
    id: Uuid,
) -> Result<User, AppCoreError> {
    let tx = db.read().await?;
    let row = tx
        .read_user(id)
        .await
        .map_err(|error| AppCoreError::from_database(*error))?;
    let user = User::try_from(row)?;
    tx.commit().await?;
    Ok(user)
}

/// Deletes one user. A missing user answers `NotFound`.
pub async fn delete_user(
    db: &Arc<dyn DatabasePool>,
    id: Uuid,
) -> Result<(), AppCoreError> {
    let tx = db.write().await?;
    let deleted = tx.delete_user(id).await?;
    if !deleted {
        return Err(AppCoreError::NotFound(id.to_string()));
    }
    tx.commit().await?;
    Ok(())
}

async fn apply_update(
    tx: &dyn DatabaseReadWrite,
    update: UserUpdate,
) -> Result<User, AppCoreError> {
    let row = tx
        .update_user(update.into())
        .await
        .map_err(|error| AppCoreError::from_database(*error))?;
    User::try_from(row)
}
