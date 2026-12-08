use sha2::{Digest, Sha256};
use std::sync::Arc;
use uuid::Uuid;

use crate::access::ensure_owner;
use crate::error::AppCoreError;
use crate::models::ApiKey;
use authenticator::{Authenticator, Caller};
use database::{DatabasePool, DatabaseReadOnly};

/// Lists the keys owned by the caller, newest first.
pub async fn list_api_keys(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
) -> Result<Vec<ApiKey>, AppCoreError> {
    let tx = db.read().await?;
    let db_keys = tx.read_api_keys_by_owner(caller.id).await?;
    let keys = db_keys
        .into_iter()
        .map(ApiKey::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    tx.commit().await?;
    Ok(keys)
}

/// Creates a key owned by the caller. Returns the raw key, which is never stored.
///
/// A hash collision aborts the transaction in Postgres, so each attempt runs in a
/// transaction of its own.
pub async fn create_api_key(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
    name: String,
    permissions: Vec<rbac::Permissions>,
) -> Result<(String, ApiKey), AppCoreError> {
    let permissions_json = serde_json::to_value(&permissions)?;
    loop {
        let raw_key = generate_random_key();
        let hash = hex_sha256(&raw_key);
        let tx = db.write().await?;
        let created = tx
            .create_api_key(caller.id, name.clone(), hash, permissions_json.clone())
            .await;
        match created {
            Ok(db_key) => {
                let api_key = ApiKey::try_from(db_key)?;
                tx.commit().await?;
                return Ok((raw_key, api_key));
            }
            Err(e) if e.is_hash_collision() => {
                tx.rollback().await?;
                continue;
            }
            Err(e) => return Err(AppCoreError::DatabaseError(e)),
        }
    }
}

/// Reads one key. A key the caller does not own answers `NotFound`.
pub async fn get_api_key(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
    id: Uuid,
) -> Result<ApiKey, AppCoreError> {
    let tx = db.read().await?;
    let (api_key, _hash) = read_owned_key(&*tx, caller, id).await?;
    tx.commit().await?;
    Ok(api_key)
}

/// Deletes one key and drops its cached validation, so it is refused at once.
/// A key the caller does not own answers `NotFound`.
///
/// The transaction is committed before the cache is told: no external call runs
/// while it is open.
pub async fn delete_api_key(
    db: &Arc<dyn DatabasePool>,
    authenticator: &Arc<dyn Authenticator>,
    caller: &Caller,
    id: Uuid,
) -> Result<(), AppCoreError> {
    let tx = db.write().await?;
    let (_api_key, hash) = read_owned_key(&*tx, caller, id).await?;
    tx.delete_api_key(id).await?;
    tx.commit().await?;
    authenticator.forget_api_key(&hash).await?;
    Ok(())
}

/// Reads one key and its hash, and refuses, as `NotFound`, a key the caller does
/// not own.
async fn read_owned_key(
    tx: &dyn DatabaseReadOnly,
    caller: &Caller,
    id: Uuid,
) -> Result<(ApiKey, String), AppCoreError> {
    let db_key = tx
        .read_api_key_by_id(id)
        .await
        .map_err(|error| AppCoreError::from_database(*error))?;
    ensure_owner(caller, db_key.owner, id)?;
    let hash = db_key.hash.clone();
    Ok((ApiKey::try_from(db_key)?, hash))
}

fn generate_random_key() -> String {
    rand::random::<[u8; 32]>()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn hex_sha256(input: &str) -> String {
    Sha256::digest(input.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// test_utils::tests_file!("_tests/test_api_key.rs");
