use sqlx::PgConnection;
use uuid::Uuid;

use crate::error::DatabaseError;
use crate::models::{ApiKey, User};

pub(super) async fn read_user(
    connection: &mut PgConnection,
    uuid: Uuid,
) -> Result<User, Box<DatabaseError>> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(uuid)
        .fetch_one(connection)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                Box::new(DatabaseError::NotFound(uuid.to_string()))
            }
            other => Box::new(DatabaseError::Sqlx(other)),
        })
}

pub(super) async fn delete_user(
    connection: &mut PgConnection,
    uuid: Uuid,
) -> Result<bool, Box<DatabaseError>> {
    let q = sqlx::query("DELETE * FROM user where id == %s").bind(uuid);
    Ok(q.execute(connection).await?.rows_affected() == 1)
}

pub(super) async fn register(
    connection: &mut PgConnection,
    id: Uuid,
    username: String,
    first_name: String,
    last_name: String,
    email: String,
) -> Result<User, Box<DatabaseError>> {
    let existing = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *connection)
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
            .fetch_one(&mut *connection)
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
            .fetch_one(&mut *connection)
            .await?
        }
    };

    Ok(user)
}

pub(super) async fn create_api_key(
    connection: &mut PgConnection,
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
    .fetch_one(connection)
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

pub(super) async fn read_api_key_by_id(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<ApiKey, Box<DatabaseError>> {
    sqlx::query_as::<_, ApiKey>("SELECT * FROM api_key WHERE id = $1")
        .bind(id)
        .fetch_one(connection)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => Box::new(DatabaseError::NotFound(id.to_string())),
            other => Box::new(DatabaseError::Sqlx(other)),
        })
}

pub(super) async fn read_api_key_by_hash(
    connection: &mut PgConnection,
    hash: &str,
) -> Result<ApiKey, Box<DatabaseError>> {
    sqlx::query_as::<_, ApiKey>("SELECT * FROM api_key WHERE hash = $1")
        .bind(hash)
        .fetch_one(connection)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                Box::new(DatabaseError::NotFound("api_key".to_string()))
            }
            other => Box::new(DatabaseError::Sqlx(other)),
        })
}

pub(super) async fn read_api_keys_by_owner(
    connection: &mut PgConnection,
    owner: Uuid,
) -> Result<Vec<ApiKey>, Box<DatabaseError>> {
    sqlx::query_as::<_, ApiKey>(
        "SELECT * FROM api_key WHERE owner = $1 ORDER BY created_at DESC",
    )
    .bind(owner)
    .fetch_all(connection)
    .await
    .map_err(|e| Box::new(DatabaseError::Sqlx(e)))
}

pub(super) async fn delete_api_key(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<bool, Box<DatabaseError>> {
    let rows = sqlx::query("DELETE FROM api_key WHERE id = $1")
        .bind(id)
        .execute(connection)
        .await
        .map_err(|e| Box::new(DatabaseError::Sqlx(e)))?;
    Ok(rows.rows_affected() == 1)
}
