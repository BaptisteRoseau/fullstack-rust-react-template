use async_trait::async_trait;
use sqlx::{FromRow, Transaction};
use tokio::sync::Mutex;
use uuid::Uuid;

use super::{crud, queries};
use crate::crud::{CrudError, CrudReadExecutor, CrudValue, CrudWriteExecutor};
use crate::database::{
    DatabaseApiKeyRead, DatabaseApiKeyWrite, DatabaseUserRead, DatabaseUserWrite,
    ReadTransaction, WriteTransaction,
};
use crate::error::DatabaseError;
use crate::models::{ApiKey, User, UserPatch};

type PgTransaction = Transaction<'static, sqlx::Postgres>;

/// A `BEGIN READ ONLY` transaction: Postgres refuses any write sent through it.
///
/// The mutex is this transaction's own, so `&self` methods can reach the
/// connection; it is never shared with another request.
pub struct PgReadTransaction {
    transaction: Mutex<PgTransaction>,
}

/// A read-write transaction. Dropped without `commit`, it is rolled back by sqlx.
pub struct PgWriteTransaction {
    transaction: Mutex<PgTransaction>,
}

impl PgReadTransaction {
    pub(super) fn new(transaction: PgTransaction) -> Self {
        Self {
            transaction: Mutex::new(transaction),
        }
    }
}

impl PgWriteTransaction {
    pub(super) fn new(transaction: PgTransaction) -> Self {
        Self {
            transaction: Mutex::new(transaction),
        }
    }
}

#[async_trait]
impl ReadTransaction for PgReadTransaction {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(self.transaction.into_inner().commit().await?)
    }

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(self.transaction.into_inner().rollback().await?)
    }
}

#[async_trait]
impl WriteTransaction for PgWriteTransaction {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(self.transaction.into_inner().commit().await?)
    }

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>> {
        Ok(self.transaction.into_inner().rollback().await?)
    }
}

/// Implements the read queries once for both transaction types.
macro_rules! impl_read_queries {
    ($transaction:ty) => {
        #[async_trait]
        impl DatabaseUserRead for $transaction {
            async fn read_user(&self, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
                queries::read_user(&mut **self.transaction.lock().await, uuid).await
            }
        }

        #[async_trait]
        impl DatabaseApiKeyRead for $transaction {
            async fn read_api_key_by_id(
                &self,
                id: Uuid,
            ) -> Result<ApiKey, Box<DatabaseError>> {
                queries::read_api_key_by_id(&mut **self.transaction.lock().await, id)
                    .await
            }

            async fn read_api_key_by_hash(
                &self,
                hash: &str,
            ) -> Result<ApiKey, Box<DatabaseError>> {
                queries::read_api_key_by_hash(&mut **self.transaction.lock().await, hash)
                    .await
            }

            async fn read_api_keys_by_owner(
                &self,
                owner: Uuid,
            ) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
                queries::read_api_keys_by_owner(
                    &mut **self.transaction.lock().await,
                    owner,
                )
                .await
            }
        }

        #[async_trait]
        impl CrudReadExecutor for $transaction {
            async fn crud_fetch_one<T>(
                &self,
                query: &str,
                args: Vec<CrudValue>,
            ) -> Result<T, CrudError>
            where
                T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
            {
                crud::fetch_one(&mut **self.transaction.lock().await, query, args).await
            }

            async fn crud_fetch_all<T>(
                &self,
                query: &str,
                args: Vec<CrudValue>,
            ) -> Result<Vec<T>, CrudError>
            where
                T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
            {
                crud::fetch_all(&mut **self.transaction.lock().await, query, args).await
            }
        }
    };
}

impl_read_queries!(PgReadTransaction);
impl_read_queries!(PgWriteTransaction);

#[async_trait]
impl CrudWriteExecutor for PgWriteTransaction {
    async fn crud_write_one<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<T, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        crud::fetch_one(&mut **self.transaction.lock().await, query, args).await
    }

    async fn crud_execute(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<u64, CrudError> {
        crud::execute(&mut **self.transaction.lock().await, query, args).await
    }
}

#[async_trait]
impl DatabaseUserWrite for PgWriteTransaction {
    async fn create_user(&self, patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        Ok(patch.execute(self).await?)
    }

    async fn update_user(&self, patch: UserPatch) -> Result<User, Box<DatabaseError>> {
        let id = patch.id;
        patch.execute(self).await.map_err(|e| match e {
            CrudError::Sqlx(sqlx::Error::RowNotFound) => {
                Box::new(DatabaseError::NotFound(id.to_string()))
            }
            other => Box::new(DatabaseError::Crud(other)),
        })
    }

    async fn delete_user(&self, uuid: Uuid) -> Result<bool, Box<DatabaseError>> {
        queries::delete_user(&mut **self.transaction.lock().await, uuid).await
    }

    async fn register(
        &self,
        id: Uuid,
        username: String,
        first_name: String,
        last_name: String,
        email: String,
    ) -> Result<User, Box<DatabaseError>> {
        queries::register(
            &mut **self.transaction.lock().await,
            id,
            username,
            first_name,
            last_name,
            email,
        )
        .await
    }
}

#[async_trait]
impl DatabaseApiKeyWrite for PgWriteTransaction {
    async fn create_api_key(
        &self,
        owner: Uuid,
        name: String,
        hash: String,
        permissions: serde_json::Value,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        queries::create_api_key(
            &mut **self.transaction.lock().await,
            owner,
            name,
            hash,
            permissions,
        )
        .await
    }

    async fn delete_api_key(&self, id: Uuid) -> Result<bool, Box<DatabaseError>> {
        queries::delete_api_key(&mut **self.transaction.lock().await, id).await
    }
}
