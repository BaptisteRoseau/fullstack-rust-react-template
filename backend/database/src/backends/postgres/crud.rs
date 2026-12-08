use std::collections::HashMap;
use std::sync::Mutex;

use sqlx::{FromRow, PgConnection};

use crate::crud::{CrudError, CrudValue};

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

pub(super) async fn fetch_one<T>(
    connection: &mut PgConnection,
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
    Ok(q.fetch_one(connection).await?)
}

pub(super) async fn fetch_all<T>(
    connection: &mut PgConnection,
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
    Ok(q.fetch_all(connection).await?)
}

pub(super) async fn execute(
    connection: &mut PgConnection,
    query: &str,
    args: Vec<CrudValue>,
) -> Result<u64, CrudError> {
    let mut q = sqlx::query(intern_sql(query));
    for arg in args {
        q = bind_crud_value_query(q, arg);
    }
    Ok(q.execute(connection).await?.rows_affected())
}
