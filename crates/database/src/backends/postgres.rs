use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::crud::{CrudError, CrudExecutor, CrudValue};
#[warn(dead_code)]
use crate::database::{DatabaseApiKey, DatabasePaymentCustomer, DatabaseUser};
use crate::error::DatabaseError;
use crate::models::{ApiKey, PaymentCustomer, User, UserPatch};
use config::Config;
use tracing::warn;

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

// sqlx 0.8+ requires `&'static str` for prepared-statement caching.
// We intern each unique SQL string so it is leaked at most once per unique query,
// bounding total allocation to the (small, finite) set of distinct SQL strings used.
static SQL_INTERN: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);

fn intern_sql(sql: &str) -> &'static str {
    let mut guard = SQL_INTERN.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(&s) = map.get(sql) {
        return s;
    }
    let leaked: &'static str = Box::leak(sql.to_string().into_boxed_str());
    map.insert(sql.to_string(), leaked);
    leaked
}

fn bind_crud_value_query_as<'q, T>(
    query: sqlx::query::QueryAs<'q, sqlx::Postgres, T, sqlx::postgres::PgArguments>,
    value: CrudValue,
) -> sqlx::query::QueryAs<'q, sqlx::Postgres, T, sqlx::postgres::PgArguments>
where
    T: for<'r> FromRow<'r, sqlx::postgres::PgRow>,
{
    match value {
        CrudValue::Uuid(v) => query.bind(v),
        CrudValue::String(v) => query.bind(v),
        CrudValue::OptionString(v) => query.bind(v),
        CrudValue::DateTime(v) => query.bind(v),
        CrudValue::OptionDateTime(v) => query.bind(v),
        CrudValue::Bool(v) => query.bind(v),
        CrudValue::OptionBool(v) => query.bind(v),
        CrudValue::I32(v) => query.bind(v),
        CrudValue::OptionI32(v) => query.bind(v),
        CrudValue::I64(v) => query.bind(v),
        CrudValue::OptionI64(v) => query.bind(v),
        CrudValue::F64(v) => query.bind(v),
        CrudValue::OptionF64(v) => query.bind(v),
        CrudValue::Json(v) => query.bind(v),
    }
}

fn bind_crud_value_query(
    query: sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments>,
    value: CrudValue,
) -> sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments> {
    match value {
        CrudValue::Uuid(v) => query.bind(v),
        CrudValue::String(v) => query.bind(v),
        CrudValue::OptionString(v) => query.bind(v),
        CrudValue::DateTime(v) => query.bind(v),
        CrudValue::OptionDateTime(v) => query.bind(v),
        CrudValue::Bool(v) => query.bind(v),
        CrudValue::OptionBool(v) => query.bind(v),
        CrudValue::I32(v) => query.bind(v),
        CrudValue::OptionI32(v) => query.bind(v),
        CrudValue::I64(v) => query.bind(v),
        CrudValue::OptionI64(v) => query.bind(v),
        CrudValue::F64(v) => query.bind(v),
        CrudValue::OptionF64(v) => query.bind(v),
        CrudValue::Json(v) => query.bind(v),
    }
}

#[async_trait]
impl CrudExecutor for Postgres {
    async fn crud_fetch_one<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<T, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        let mut q = sqlx::query_as::<_, T>(intern_sql(query));
        for arg in args {
            q = bind_crud_value_query_as(q, arg);
        }
        Ok(q.fetch_one(&self.pool).await?)
    }

    async fn crud_fetch_all<T>(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<Vec<T>, CrudError>
    where
        T: for<'r> FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        let mut q = sqlx::query_as::<_, T>(intern_sql(query));
        for arg in args {
            q = bind_crud_value_query_as(q, arg);
        }
        Ok(q.fetch_all(&self.pool).await?)
    }

    async fn crud_execute(
        &self,
        query: &str,
        args: Vec<CrudValue>,
    ) -> Result<u64, CrudError> {
        let mut q = sqlx::query(intern_sql(query));
        for arg in args {
            q = bind_crud_value_query(q, arg);
        }
        Ok(q.execute(&self.pool).await?.rows_affected())
    }
}

#[async_trait]
impl DatabaseUser for Postgres {
    async fn create_user(
        &mut self,
        patch: UserPatch,
    ) -> Result<User, Box<DatabaseError>> {
        Ok(patch.execute(self).await?)
    }
    async fn update_user(
        &mut self,
        patch: UserPatch,
    ) -> Result<User, Box<DatabaseError>> {
        let id = patch.id;
        patch.execute(self).await.map_err(|e| match e {
            CrudError::Sqlx(sqlx::Error::RowNotFound) => {
                Box::new(DatabaseError::NotFound(id.to_string()))
            }
            other => Box::new(DatabaseError::Crud(other)),
        })
    }
    async fn read_user(&self, uuid: Uuid) -> Result<User, Box<DatabaseError>> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(uuid)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => {
                    Box::new(DatabaseError::NotFound(uuid.to_string()))
                }
                other => Box::new(DatabaseError::Sqlx(other)),
            })
    }
    async fn delete_user(&mut self, uuid: Uuid) -> Result<bool, Box<DatabaseError>> {
        let q = sqlx::query("DELETE * FROM user where id == %s").bind(uuid);
        Ok(q.execute(&self.pool).await?.rows_affected() == 1)
    }

    async fn register(
        &mut self,
        id: Uuid,
        username: String,
        first_name: String,
        last_name: String,
        email: String,
    ) -> Result<User, Box<DatabaseError>> {
        let existing = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        let user = match existing {
            None => {
                sqlx::query_as::<_, User>(
                    "INSERT INTO users (id, username, first_name, last_name, email) \
                     VALUES ($1, $2, $3, $4, $5) RETURNING *",
                )
                .bind(id)
                .bind(username)
                .bind(first_name)
                .bind(last_name)
                .bind(email)
                .fetch_one(&self.pool)
                .await?
            }
            Some(current) if current.username == username && current.email == email => {
                current
            }
            Some(_) => {
                sqlx::query_as::<_, User>(
                    "UPDATE users SET username = $1, email = $2 WHERE id = $3 \
                     RETURNING *",
                )
                .bind(username)
                .bind(email)
                .bind(id)
                .fetch_one(&self.pool)
                .await?
            }
        };

        Ok(user)
    }
}

#[async_trait]
impl DatabaseApiKey for Postgres {
    async fn create_api_key(
        &mut self,
        owner: Uuid,
        name: String,
        hash: String,
        permissions: serde_json::Value,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        let result = sqlx::query_as::<_, ApiKey>(
            "INSERT INTO api_key (owner, name, hash, permissions) VALUES ($1, $2, $3, $4) RETURNING *",
        )
        .bind(owner)
        .bind(name)
        .bind(hash)
        .bind(permissions)
        .fetch_one(&self.pool)
        .await;

        match result {
            Ok(key) => Ok(key),
            Err(sqlx::Error::Database(db_err))
                if db_err.constraint() == Some("api_key_hash_key") =>
            {
                Err(Box::new(DatabaseError::HashCollision))
            }
            Err(e) => Err(Box::new(DatabaseError::Sqlx(e))),
        }
    }

    async fn read_api_key_by_id(&self, id: Uuid) -> Result<ApiKey, Box<DatabaseError>> {
        sqlx::query_as::<_, ApiKey>("SELECT * FROM api_key WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => {
                    Box::new(DatabaseError::NotFound(id.to_string()))
                }
                other => Box::new(DatabaseError::Sqlx(other)),
            })
    }

    async fn read_api_key_by_hash(
        &self,
        hash: &str,
    ) -> Result<ApiKey, Box<DatabaseError>> {
        sqlx::query_as::<_, ApiKey>("SELECT * FROM api_key WHERE hash = $1")
            .bind(hash)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => {
                    Box::new(DatabaseError::NotFound("api_key".to_string()))
                }
                other => Box::new(DatabaseError::Sqlx(other)),
            })
    }

    async fn read_api_keys_by_owner(
        &self,
        owner: Uuid,
    ) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
        sqlx::query_as::<_, ApiKey>(
            "SELECT * FROM api_key WHERE owner = $1 ORDER BY created_at DESC",
        )
        .bind(owner)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| Box::new(DatabaseError::Sqlx(e)))
    }

    async fn delete_api_key(&mut self, id: Uuid) -> Result<bool, Box<DatabaseError>> {
        let rows = sqlx::query("DELETE FROM api_key WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| Box::new(DatabaseError::Sqlx(e)))?;
        Ok(rows.rows_affected() == 1)
    }
}

#[async_trait]
impl DatabasePaymentCustomer for Postgres {
    async fn create_payment_customer(
        &mut self,
        user_id: Uuid,
        provider_customer_id: String,
    ) -> Result<PaymentCustomer, Box<DatabaseError>> {
        let result = sqlx::query_as::<_, PaymentCustomer>(
            "INSERT INTO payment_customer (user_id, provider_customer_id) VALUES ($1, $2) RETURNING *",
        )
        .bind(user_id)
        .bind(provider_customer_id)
        .fetch_one(&self.pool)
        .await;

        match result {
            Ok(customer) => Ok(customer),
            Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
                Err(Box::new(DatabaseError::HashCollision))
            }
            Err(e) => Err(Box::new(DatabaseError::Sqlx(e))),
        }
    }

    async fn read_payment_customer_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<PaymentCustomer, Box<DatabaseError>> {
        sqlx::query_as::<_, PaymentCustomer>(
            "SELECT * FROM payment_customer WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                Box::new(DatabaseError::NotFound(user_id.to_string()))
            }
            other => Box::new(DatabaseError::Sqlx(other)),
        })
    }

    async fn read_payment_customer_by_provider_id(
        &self,
        provider_customer_id: &str,
    ) -> Result<PaymentCustomer, Box<DatabaseError>> {
        sqlx::query_as::<_, PaymentCustomer>(
            "SELECT * FROM payment_customer WHERE provider_customer_id = $1",
        )
        .bind(provider_customer_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                Box::new(DatabaseError::NotFound(provider_customer_id.to_string()))
            }
            other => Box::new(DatabaseError::Sqlx(other)),
        })
    }
}
