//! In-memory [`Database`] test double, shared by downstream crates' tests.
//!
//! Enable via the `test-utils` feature (add it under `[dev-dependencies]`, not
//! `[dependencies]`, so it never leaks into non-test builds).

use std::{cmp::Reverse, collections::HashMap, sync::Mutex};

use async_trait::async_trait;
use uuid::Uuid;

use crate::database::{DatabaseApiKey, DatabaseUser};
use crate::error::DatabaseError;
use crate::models::{ApiKey, User, UserPatch};

/// In-memory `Database` backed by `HashMap`s behind `std::sync::Mutex`es. Seed
/// state through the public fields (e.g. `MockDatabase { api_keys_by_hash:
/// Mutex::new(keys), ..Default::default() }`) before exercising the code under
/// test. Each method holds a lock only for its own body, never across an `.await`.
///
/// `create_user` is intentionally left unimplemented: the real `Postgres`
/// implementation is currently broken (it never inserts), so a working mock
/// here would silently diverge from production behavior.
#[derive(Default)]
pub struct MockDatabase {
    pub users: Mutex<HashMap<Uuid, User>>,
    pub api_keys_by_id: Mutex<HashMap<Uuid, ApiKey>>,
    pub api_keys_by_hash: Mutex<HashMap<String, ApiKey>>,
}

#[async_trait]
impl DatabaseUser for MockDatabase {
    async fn create_user(&self, _patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        unimplemented!("create_user is broken upstream; see Postgres::create_user")
    }

    async fn update_user(&self, patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        let mut users = lock(&self.users);
        let user = users
            .get_mut(&patch.id)
            .ok_or_else(|| Box::new(DatabaseError::NotFound(patch.id.to_string())))?;

        if let Some(username) = patch.username {
            user.username = username;
        }
        if let Some(first_name) = patch.first_name {
            user.first_name = first_name;
        }
        if let Some(last_name) = patch.last_name {
            user.last_name = last_name;
        }
        if let Some(email) = patch.email {
            user.email = email;
        }
        if let Some(permissions) = patch.permissions {
            user.permissions = permissions;
        }
        user.updated_at = chrono::Utc::now();

        Ok(user.clone())
    }

    async fn read_user(&self, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
        lock(&self.users)
            .get(&uuid)
            .cloned()
            .ok_or_else(|| Box::new(DatabaseError::NotFound(uuid.to_string())))
    }

    async fn delete_user(&self, uuid: Uuid) -> Result<bool, Box<DatabaseError>> {
        Ok(lock(&self.users).remove(&uuid).is_some())
    }

    async fn register(
        &self,
        id: Uuid,
        username: String,
        first_name: String,
        last_name: String,
        email: String,
    ) -> Result<User, Box<DatabaseError>> {
        let now = chrono::Utc::now();
        let mut users = lock(&self.users);
        let user = users.entry(id).or_insert_with(|| User {
            id,
            username: username.clone(),
            first_name: first_name.clone(),
            last_name: last_name.clone(),
            email: email.clone(),
            permissions: serde_json::Value::Array(Vec::new()),
            created_at: now,
            updated_at: now,
        });

        if user.username != username || user.email != email {
            user.username = username;
            user.email = email;
            user.updated_at = now;
        }

        Ok(user.clone())
    }
}

#[async_trait]
impl DatabaseApiKey for MockDatabase {
    async fn create_api_key(
        &self,
        owner: Uuid,
        name: String,
        hash: String,
        permissions: serde_json::Value,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        let mut api_keys_by_hash = lock(&self.api_keys_by_hash);
        if api_keys_by_hash.contains_key(&hash) {
            return Err(Box::new(DatabaseError::HashCollision));
        }

        let now = chrono::Utc::now();
        let key = ApiKey {
            id: Uuid::new_v4(),
            hash: hash.clone(),
            name,
            owner,
            permissions,
            created_at: now,
            updated_at: now,
        };
        api_keys_by_hash.insert(hash, key.clone());
        lock(&self.api_keys_by_id).insert(key.id, key.clone());
        Ok(key)
    }

    async fn read_api_key_by_id(&self, id: Uuid) -> Result<ApiKey, Box<DatabaseError>> {
        lock(&self.api_keys_by_id)
            .get(&id)
            .cloned()
            .ok_or_else(|| Box::new(DatabaseError::NotFound(id.to_string())))
    }

    async fn read_api_key_by_hash(
        &self,
        hash: &str,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        lock(&self.api_keys_by_hash)
            .get(hash)
            .cloned()
            .ok_or_else(|| Box::new(DatabaseError::NotFound(hash.to_string())))
    }

    async fn read_api_keys_by_owner(
        &self,
        owner: Uuid,
    ) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
        let mut keys: Vec<ApiKey> = lock(&self.api_keys_by_id)
            .values()
            .filter(|key| key.owner == owner)
            .cloned()
            .collect();
        keys.sort_by_key(|key| Reverse(key.created_at));
        Ok(keys)
    }

    async fn delete_api_key(&self, id: Uuid) -> Result<bool, Box<DatabaseError>> {
        let mut api_keys_by_hash = lock(&self.api_keys_by_hash);
        let Some(key) = lock(&self.api_keys_by_id).remove(&id) else {
            return Ok(false);
        };
        api_keys_by_hash.remove(&key.hash);
        Ok(true)
    }
}

/// Locks one table. A test that panicked while holding it leaves the data as it
/// was, which is still worth reading, so a poisoned lock is not an error here.
fn lock<T>(table: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    table
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
