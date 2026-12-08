use crate::database::{
    DatabaseApiKeyRead, DatabaseApiKeyWrite, DatabaseUserRead, DatabaseUserWrite,
};

/// Every query that never writes. A [`crate::ReadTransaction`] offers only these.
pub trait DatabaseReadOnly: DatabaseUserRead + DatabaseApiKeyRead + Send + Sync {}

impl<T: DatabaseUserRead + DatabaseApiKeyRead + Send + Sync> DatabaseReadOnly for T {}

/// Every query, reads and writes. A [`crate::WriteTransaction`] offers these.
pub trait DatabaseReadWrite:
    DatabaseReadOnly + DatabaseUserWrite + DatabaseApiKeyWrite
{
}

impl<T: DatabaseReadOnly + DatabaseUserWrite + DatabaseApiKeyWrite> DatabaseReadWrite
    for T
{
}
