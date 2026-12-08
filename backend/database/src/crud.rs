use async_trait::async_trait;
use sqlx::FromRow;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CrudError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error("Not found: {0}")]
    NotFound(String),
}

/// Type-erased query parameter value.
///
/// Used by the Crud derive macro to pass parameters to the CRUD executors
/// without coupling generated code to a specific database driver.
#[derive(Debug, Clone)]
pub enum CrudValue {
    Uuid(uuid::Uuid),
    String(String),
    OptionString(Option<String>),
    DateTime(chrono::DateTime<chrono::Utc>),
    OptionDateTime(Option<chrono::DateTime<chrono::Utc>>),
    Bool(bool),
    OptionBool(Option<bool>),
    I32(i32),
    OptionI32(Option<i32>),
    I64(i64),
    OptionI64(Option<i64>),
    F64(f64),
    OptionF64(Option<f64>),
    Json(serde_json::Value),
}

/// Runs the queries of the CRUD helpers that only read.
///
/// Implemented by the read and the write transactions of a backend. The generated
/// `read_by_*` functions take it, so they run inside either kind of transaction.
#[async_trait]
pub trait CrudReadExecutor: Send + Sync {
    async fn crud_fetch_one<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<T, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin;

    async fn crud_fetch_all<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<Vec<T>, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin;
}

/// Runs the queries of the CRUD helpers that write.
///
/// Implemented by the write transaction of a backend only. The generated `create`,
/// `delete` and patch `execute` take it, so they cannot run in a read transaction.
#[async_trait]
pub trait CrudWriteExecutor: CrudReadExecutor {
    /// Runs a writing statement that returns one row, such as `UPDATE … RETURNING *`.
    async fn crud_write_one<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<T, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin;

    async fn crud_execute(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<u64, CrudError>;
}
