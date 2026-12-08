//! In-memory [`DatabasePool`] test double, shared by downstream crates' tests.
//!
//! Enable via the `test-utils` feature (add it under `[dev-dependencies]`, not
//! `[dependencies]`, so it never leaks into non-test builds).

use std::{
    cmp::Reverse,
    collections::HashMap,
    sync::{Arc, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard},
};

use async_trait::async_trait;
use uuid::Uuid;

use crate::database::{
    DatabaseApiKeyRead, DatabaseApiKeyWrite, DatabasePool, DatabaseUserRead,
    DatabaseUserWrite, ReadTransaction, WriteTransaction,
};
use crate::error::DatabaseError;
use crate::models::{ApiKey, User, UserPatch};

/// The rows of the in-memory database.
#[derive(Default, Clone)]
pub struct MockTables {
    pub users: HashMap<Uuid, User>,
    pub api_keys_by_id: HashMap<Uuid, ApiKey>,
    pub api_keys_by_hash: HashMap<String, ApiKey>,
}

/// In-memory [`DatabasePool`]. Seed it with [`MockPool::new`], read what a test
/// left behind with [`MockPool::tables`].
///
/// A write transaction records its writes and applies them to the shared tables
/// on `commit`; `rollback` or a drop discards them. A read transaction reads the
/// shared tables. A lock is held only for the body of one call, never across an
/// `.await`.
///
/// `create_user` is intentionally left unimplemented: the real `Postgres`
/// implementation is currently broken (it never inserts), so a working mock
/// here would silently diverge from production behavior.
#[derive(Default, Clone)]
pub struct MockPool {
    tables: Arc<RwLock<MockTables>>,
}

impl MockPool {
    pub fn new(tables: MockTables) -> Self {
        Self {
            tables: Arc::new(RwLock::new(tables)),
        }
    }

    /// A copy of the committed rows.
    pub fn tables(&self) -> MockTables {
        read(&self.tables).clone()
    }
}

#[async_trait]
impl DatabasePool for MockPool {
    async fn read(&self) -> Result<Box<dyn ReadTransaction>, Box<DatabaseError>> {
        Ok(Box::new(MockReadTransaction {
            tables: Arc::clone(&self.tables),
        }))
    }

    async fn write(&self) -> Result<Box<dyn WriteTransaction>, Box<DatabaseError>> {
        Ok(Box::new(MockWriteTransaction {
            tables: Arc::clone(&self.tables),
            pending: Mutex::new(Vec::new()),
        }))
    }
}

struct MockReadTransaction {
    tables: Arc<RwLock<MockTables>>,
}

struct MockWriteTransaction {
    tables: Arc<RwLock<MockTables>>,
    pending: Mutex<Vec<MockWrite>>,
}

/// One write waiting for `commit`.
#[derive(Clone)]
enum MockWrite {
    PutUser(User),
    DeleteUser(Uuid),
    PutApiKey(ApiKey),
    DeleteApiKey(Uuid),
}

impl MockWrite {
    fn apply(&self, tables: &mut MockTables) {
        match self {
            MockWrite::PutUser(user) => {
                tables.users.insert(user.id, user.clone());
            }
            MockWrite::DeleteUser(id) => {
                tables.users.remove(id);
            }
            MockWrite::PutApiKey(key) => {
                tables
                    .api_keys_by_hash
                    .insert(key.hash.clone(), key.clone());
                tables.api_keys_by_id.insert(key.id, key.clone());
            }
            MockWrite::DeleteApiKey(id) => {
                if let Some(key) = tables.api_keys_by_id.remove(id) {
                    tables.api_keys_by_hash.remove(&key.hash);
                }
            }
        }
    }
}

impl MockWriteTransaction {
    /// The committed rows with this transaction's own writes applied on top.
    fn view(&self) -> MockTables {
        let mut tables = read(&self.tables).clone();
        for write in lock(&self.pending).iter() {
            write.apply(&mut tables);
        }
        tables
    }

    fn record(&self, write: MockWrite) {
        lock(&self.pending).push(write);
    }
}

#[async_trait]
impl ReadTransaction for MockReadTransaction {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(())
    }

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(())
    }
}

#[async_trait]
impl WriteTransaction for MockWriteTransaction {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        let pending = std::mem::take(&mut *lock(&self.pending));
        let mut tables = write(&self.tables);
        for write in &pending {
            write.apply(&mut tables);
        }
        Ok(())
    }

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(())
    }
}

#[async_trait]
impl DatabaseUserRead for MockReadTransaction {
    async fn read_user(&self, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
        find_user(&read(&self.tables), uuid)
    }
}

#[async_trait]
impl DatabaseUserRead for MockWriteTransaction {
    async fn read_user(&self, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
        find_user(&self.view(), uuid)
    }
}

#[async_trait]
impl DatabaseApiKeyRead for MockReadTransaction {
    async fn read_api_key_by_id(&self, id: Uuid) -> Result<ApiKey, Box<DatabaseError>> {
        find_api_key_by_id(&read(&self.tables), id)
    }

    async fn read_api_key_by_hash(
        &self,
        hash: &str,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        find_api_key_by_hash(&read(&self.tables), hash)
    }

    async fn read_api_keys_by_owner(
        &self,
        owner: Uuid,
    ) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
        Ok(find_api_keys_by_owner(&read(&self.tables), owner))
    }
}

#[async_trait]
impl DatabaseApiKeyRead for MockWriteTransaction {
    async fn read_api_key_by_id(&self, id: Uuid) -> Result<ApiKey, Box<DatabaseError>> {
        find_api_key_by_id(&self.view(), id)
    }

    async fn read_api_key_by_hash(
        &self,
        hash: &str,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        find_api_key_by_hash(&self.view(), hash)
    }

    async fn read_api_keys_by_owner(
        &self,
        owner: Uuid,
    ) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
        Ok(find_api_keys_by_owner(&self.view(), owner))
    }
}

#[async_trait]
impl DatabaseUserWrite for MockWriteTransaction {
    async fn create_user(&self, _patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        unimplemented!("create_user is broken upstream; see Postgres::create_user")
    }

    async fn update_user(&self, patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        let mut user = find_user(&self.view(), patch.id)?;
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

        self.record(MockWrite::PutUser(user.clone()));
        Ok(user)
    }

    async fn delete_user(&self, uuid: Uuid) -> Result<bool, Box<DatabaseError>> {
        if !self.view().users.contains_key(&uuid) {
            return Ok(false);
        }
        self.record(MockWrite::DeleteUser(uuid));
        Ok(true)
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
        let user = match self.view().users.get(&id).cloned() {
            None => User {
                id,
                username,
                first_name,
                last_name,
                email,
                permissions: serde_json::Value::Array(Vec::new()),
                created_at: now,
                updated_at: now,
            },
            Some(current) if current.username == username && current.email == email => {
                return Ok(current);
            }
            Some(current) => User {
                username,
                email,
                updated_at: now,
                ..current
            },
        };

        self.record(MockWrite::PutUser(user.clone()));
        Ok(user)
    }
}

#[async_trait]
impl DatabaseApiKeyWrite for MockWriteTransaction {
    async fn create_api_key(
        &self,
        owner: Uuid,
        name: String,
        hash: String,
        permissions: serde_json::Value,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        if self.view().api_keys_by_hash.contains_key(&hash) {
            return Err(Box::new(DatabaseError::HashCollision));
        }

        let now = chrono::Utc::now();
        let key = ApiKey {
            id: Uuid::new_v4(),
            hash,
            name,
            owner,
            permissions,
            created_at: now,
            updated_at: now,
        };
        self.record(MockWrite::PutApiKey(key.clone()));
        Ok(key)
    }

    async fn delete_api_key(&self, id: Uuid) -> Result<bool, Box<DatabaseError>> {
        if !self.view().api_keys_by_id.contains_key(&id) {
            return Ok(false);
        }
        self.record(MockWrite::DeleteApiKey(id));
        Ok(true)
    }
}

fn find_user(tables: &MockTables, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
    tables
        .users
        .get(&uuid)
        .cloned()
        .ok_or_else(|| Box::new(DatabaseError::NotFound(uuid.to_string())))
}

fn find_api_key_by_id(
    tables: &MockTables,
    id: Uuid,
) -> Result<ApiKey, Box<DatabaseError>> {
    tables
        .api_keys_by_id
        .get(&id)
        .cloned()
        .ok_or_else(|| Box::new(DatabaseError::NotFound(id.to_string())))
}

fn find_api_key_by_hash(
    tables: &MockTables,
    hash: &str,
) -> Result<ApiKey, Box<DatabaseError>> {
    tables
        .api_keys_by_hash
        .get(hash)
        .cloned()
        .ok_or_else(|| Box::new(DatabaseError::NotFound(hash.to_string())))
}

fn find_api_keys_by_owner(tables: &MockTables, owner: Uuid) -> Vec<ApiKey> {
    let mut keys: Vec<ApiKey> = tables
        .api_keys_by_id
        .values()
        .filter(|key| key.owner == owner)
        .cloned()
        .collect();
    keys.sort_by_key(|key| Reverse(key.created_at));
    keys
}

/// A test that panicked while holding a lock leaves the data as it was, which is
/// still worth reading, so a poisoned lock is not an error here.
fn read(tables: &RwLock<MockTables>) -> RwLockReadGuard<'_, MockTables> {
    tables
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn write(tables: &RwLock<MockTables>) -> RwLockWriteGuard<'_, MockTables> {
    tables
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
