use std::time::Duration;

use sqlx::PgPool;
use testcontainers::core::ContainerPort::Tcp;
use testcontainers::core::WaitFor;
use testcontainers::{ContainerAsync, GenericImage, ImageExt, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::redis::Redis;

pub struct Containers {
    _postgres: ContainerAsync<Postgres>,
    _redis: ContainerAsync<Redis>,
    _keycloak: ContainerAsync<GenericImage>,
    _stripe_mock: ContainerAsync<GenericImage>,
    pub postgres_port: u16,
    pub redis_port: u16,
    pub keycloak_port: u16,
    pub stripe_mock_port: u16,
    pub pool: PgPool,
}

impl Containers {
    pub async fn start() -> Self {
        let (postgres, redis, keycloak, stripe_mock) = tokio::join!(
            start_postgres(),
            start_redis(),
            start_keycloak(),
            start_stripe_mock()
        );

        let postgres_port = postgres
            .get_host_port_ipv4(5432)
            .await
            .expect("postgres port");
        let redis_port = redis.get_host_port_ipv4(6379).await.expect("redis port");
        let keycloak_port = keycloak
            .get_host_port_ipv4(KEYCLOAK_PORT)
            .await
            .expect("keycloak port");
        let stripe_mock_port = stripe_mock
            .get_host_port_ipv4(STRIPE_MOCK_PORT)
            .await
            .expect("stripe-mock port");

        let pool = PgPool::connect(&database_url(postgres_port))
            .await
            .expect("failed to connect to postgres");
        sqlx::migrate!("../../database/migrations")
            .run(&pool)
            .await
            .expect("migrations failed");

        Self {
            _postgres: postgres,
            _redis: redis,
            _keycloak: keycloak,
            _stripe_mock: stripe_mock,
            postgres_port,
            redis_port,
            keycloak_port,
            stripe_mock_port,
            pool,
        }
    }
}

pub fn database_url(port: u16) -> String {
    format!(
        "postgres://{POSTGRES_USER}:{POSTGRES_PASSWORD}@127.0.0.1:{port}/{POSTGRES_DATABASE}"
    )
}

async fn start_postgres() -> ContainerAsync<Postgres> {
    Postgres::default()
        .with_init_sql(UUIDV7_INIT_SQL.as_bytes().to_vec())
        .with_env_var("LANG", "en_US.utf8")
        .start()
        .await
        .expect("failed to start postgres")
}

async fn start_redis() -> ContainerAsync<Redis> {
    Redis::default()
        .start()
        .await
        .expect("failed to start redis")
}

async fn start_keycloak() -> ContainerAsync<GenericImage> {
    GenericImage::new(KEYCLOAK_IMAGE, KEYCLOAK_TAG)
        .with_exposed_port(Tcp(KEYCLOAK_PORT))
        .with_wait_for(WaitFor::message_on_stdout("started in"))
        .with_cmd(["start-dev", "--import-realm"])
        .with_env_var("KC_BOOTSTRAP_ADMIN_USERNAME", "admin")
        .with_env_var("KC_BOOTSTRAP_ADMIN_PASSWORD", "admin")
        .with_copy_to(
            "/opt/keycloak/data/import/realm-export.json",
            REALM_EXPORT.as_bytes().to_vec(),
        )
        .with_startup_timeout(KEYCLOAK_STARTUP_TIMEOUT)
        .start()
        .await
        .expect("failed to start keycloak")
}

async fn start_stripe_mock() -> ContainerAsync<GenericImage> {
    GenericImage::new(STRIPE_MOCK_IMAGE, STRIPE_MOCK_TAG)
        .with_exposed_port(Tcp(STRIPE_MOCK_PORT))
        .with_wait_for(WaitFor::message_on_stdout("Listening for HTTP"))
        .start()
        .await
        .expect("failed to start stripe-mock")
}

pub const POSTGRES_USER: &str = "postgres";
pub const POSTGRES_PASSWORD: &str = "postgres";
pub const POSTGRES_DATABASE: &str = "postgres";

const KEYCLOAK_IMAGE: &str = "quay.io/keycloak/keycloak";
const KEYCLOAK_TAG: &str = "26.6.4";
const KEYCLOAK_PORT: u16 = 8080;
const KEYCLOAK_STARTUP_TIMEOUT: Duration = Duration::from_secs(300);
const STRIPE_MOCK_IMAGE: &str = "stripe/stripe-mock";
const STRIPE_MOCK_TAG: &str = "v0.206.0";
const STRIPE_MOCK_PORT: u16 = 12111;

const REALM_EXPORT: &str = include_str!("../assets/realm-export.json");

const UUIDV7_INIT_SQL: &str = r#"
CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE OR REPLACE FUNCTION uuidv7() RETURNS uuid AS $$
  SELECT encode(
    overlay(
      overlay(
        gen_random_bytes(16)
        placing substring(int8send((extract(epoch from clock_timestamp())*1000)::bigint) from 3)
        from 1 for 6
      )
      placing '\x7000'::bytea
      from 7 for 2
    ),
    'hex'
  )::uuid
$$ LANGUAGE SQL;
"#;
