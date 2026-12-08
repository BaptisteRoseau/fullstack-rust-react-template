//! Runs the database trait suite against the `Postgres` backend, plus the checks
//! only Postgres can make.

use std::sync::Arc;

use database::backends::Postgres;
use database::crud::{CrudError, CrudReadExecutor, CrudValue};
use database::models::User;
use sqlx::PgPool;
use test_trait::{Runtime, TestSuite, Trial};
use testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres as PgImage;

#[path = "../trait_tests.rs"]
mod trait_tests;

test_trait::test_trait_main!(PostgresFixture);

struct PostgresFixture {
    _container: ContainerAsync<PgImage>,
    connection_string: String,
}

impl TestSuite for PostgresFixture {
    async fn start() -> Self {
        Self::start_container().await
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        let fixture = Arc::clone(&self);
        let runtime = Arc::clone(&rt);
        let mut trials = trait_tests::suite::trials(rt, move || {
            let fixture = self.clone();
            async move { fixture.make_postgres().await }
        });
        trials.push(Trial::test("read_transaction_refuses_writes", move || {
            runtime.block_on(fixture.read_transaction_refuses_writes())
        }));
        trials
    }
}

impl PostgresFixture {
    async fn start_container() -> Self {
        let container = PgImage::default()
            .with_init_sql(UUIDV7_INIT_SQL.as_bytes().to_vec())
            .with_env_var("LANG", "en_US.utf8")
            .start()
            .await
            .expect("failed to start postgres container");
        let port = container.get_host_port_ipv4(5432).await.unwrap();
        let connection_string =
            format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");

        let pool = PgPool::connect(&connection_string)
            .await
            .expect("failed to connect for migrations");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations failed");

        Self {
            _container: container,
            connection_string,
        }
    }

    /// A write sent through a `read()` transaction, here as raw SQL through the
    /// CRUD read executor, is refused by Postgres with `read_only_sql_transaction`.
    async fn read_transaction_refuses_writes(&self) -> Result<(), test_trait::Failed> {
        let postgres = self.make_postgres().await;
        let tx = postgres
            .begin_read()
            .await
            .expect("opening a read transaction");
        let id = uuid::Uuid::new_v4();
        let result = tx
            .crud_fetch_one::<User>(
                "INSERT INTO users (id, username, first_name, last_name, email) \
                 VALUES ($1, $2, $3, $4, $5) RETURNING *",
                vec![
                    CrudValue::Uuid(id),
                    CrudValue::String(format!("readonly-{id}")),
                    CrudValue::String("Read".into()),
                    CrudValue::String("Only".into()),
                    CrudValue::String(format!("readonly-{id}@example.com")),
                ],
            )
            .await;

        let code = match &result {
            Err(CrudError::Sqlx(sqlx::Error::Database(error))) => error.code(),
            _ => None,
        };
        assert_eq!(
            code.as_deref(),
            Some(READ_ONLY_SQL_TRANSACTION),
            "a write inside read() must be refused, got {result:?}"
        );
        Ok(())
    }

    async fn make_postgres(&self) -> Postgres {
        Postgres::try_from_url(&self.connection_string)
            .await
            .expect("failed to create Postgres client")
    }
}

/// The SQLSTATE Postgres answers to a write inside a `READ ONLY` transaction.
const READ_ONLY_SQL_TRANSACTION: &str = "25006";

const UUIDV7_INIT_SQL: &str = r#"
CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE OR REPLACE FUNCTION uuidv7() RETURNS uuid AS $$
  -- UUIDv7: 48-bit unix_ms | 4-bit version(7) | 12-bit seq | 2-bit variant | 62-bit random
  SELECT encode(
    overlay(
      overlay(
        gen_random_bytes(16)
        placing substring(int8send((extract(epoch from clock_timestamp())*1000)::bigint) from 3)
        from 1 for 6
      )
      placing '\x7000'::bytea  -- version nibble = 7, clear lower 4 bits of byte 6
      from 7 for 2
    ),
    'hex'
  )::uuid
$$ LANGUAGE SQL;
"#;
