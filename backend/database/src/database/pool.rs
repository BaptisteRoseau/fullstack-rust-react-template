use async_trait::async_trait;

use crate::database::{DatabaseReadOnly, DatabaseReadWrite};
use crate::error::DatabaseError;

/// The entry point to the database: every query runs inside a transaction it opens.
///
/// Nothing commits or rolls back on its own. End each transaction with
/// [`ReadTransaction::commit`] / [`WriteTransaction::commit`] or `rollback`; a
/// transaction dropped without either is rolled back.
#[async_trait]
pub trait DatabasePool: Send + Sync {
    /// Opens a read-only transaction.
    async fn read(&self) -> Result<Box<dyn ReadTransaction>, Box<DatabaseError>>;

    /// Opens a read-write transaction.
    async fn write(&self) -> Result<Box<dyn WriteTransaction>, Box<DatabaseError>>;
}

/// A read-only transaction, opened by [`DatabasePool::read`].
#[must_use = "a transaction must end with commit() or rollback()"]
#[async_trait]
pub trait ReadTransaction: DatabaseReadOnly {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>>;

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>>;
}

/// A read-write transaction, opened by [`DatabasePool::write`].
#[must_use = "a transaction must end with commit() or rollback()"]
#[async_trait]
pub trait WriteTransaction: DatabaseReadWrite {
    async fn commit(self: Box<Self>) -> Result<(), Box<DatabaseError>>;

    async fn rollback(self: Box<Self>) -> Result<(), Box<DatabaseError>>;
}
