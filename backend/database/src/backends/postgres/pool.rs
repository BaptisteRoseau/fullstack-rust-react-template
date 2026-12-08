use async_trait::async_trait;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tracing::warn;

use super::transaction::{PgReadTransaction, PgWriteTransaction};
use crate::database::{DatabasePool, ReadTransaction, WriteTransaction};
use crate::error::DatabaseError;
use config::Config;

#[derive(Clone)]
pub struct Postgres {
    pool: PgPool,
}

impl Postgres {
    pub async fn try_from(config: &Config) -> Result<Self, DatabaseError> {
        let url = format!(
            "postgres://{}:{}@{}:{}/{}",
            config.postgres.user,
            config.postgres.password,
            config.postgres.host,
            config.postgres.port,
            config.postgres.database,
        );
        let pool = PgPoolOptions::new().max_connections(10).connect(&url).await;
        match pool {
            Ok(pool) => Ok(Self { pool }),
            Err(e) => {
                warn!("Could not connect to database yet: {e}");
                let pool = PgPoolOptions::new()
                    .max_connections(10)
                    .connect_lazy(&url)?;
                Ok(Self { pool })
            }
        }
    }

    pub async fn try_from_url(url: &str) -> Result<Self, DatabaseError> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(url)
            .await?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

impl Postgres {
    /// Opens a read-only transaction, typed as the Postgres backend's own.
    pub async fn begin_read(&self) -> Result<PgReadTransaction, Box<DatabaseError>> {
        Ok(PgReadTransaction::new(
            self.pool.begin_with("BEGIN READ ONLY").await?,
        ))
    }

    /// Opens a read-write transaction, typed as the Postgres backend's own.
    pub async fn begin_write(&self) -> Result<PgWriteTransaction, Box<DatabaseError>> {
        Ok(PgWriteTransaction::new(self.pool.begin().await?))
    }
}

#[async_trait]
impl DatabasePool for Postgres {
    async fn read(&self) -> Result<Box<dyn ReadTransaction>, Box<DatabaseError>> {
        Ok(Box::new(self.begin_read().await?))
    }

    async fn write(&self) -> Result<Box<dyn WriteTransaction>, Box<DatabaseError>> {
        Ok(Box::new(self.begin_write().await?))
    }
}
