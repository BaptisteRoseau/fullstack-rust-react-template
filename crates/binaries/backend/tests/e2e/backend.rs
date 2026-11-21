use std::net::TcpListener;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::{Child, Command};

use crate::containers::{
    Containers, POSTGRES_DATABASE, POSTGRES_PASSWORD, POSTGRES_USER,
};

pub const STRIPE_SECRET_KEY: &str = "sk_test_stripemockfixturekey123";
pub const STRIPE_WEBHOOK_SECRET: &str = "whsec_end_to_end_tests";
pub const KEYCLOAK_REDIRECT_URL: &str = "http://localhost:9999/callback";

const STARTUP_TIMEOUT: Duration = Duration::from_secs(90);

pub struct Backend {
    _process: Child,
    pub base_url: String,
}

impl Backend {
    pub async fn start(containers: &Containers) -> Self {
        let port = free_port();
        let issuer = format!(
            "http://127.0.0.1:{}/realms/oidc-test-realm",
            containers.keycloak_port
        );
        let process = Command::new(env!("CARGO_BIN_EXE_backend"))
            .env("IP", "127.0.0.1")
            .env("PORT", port.to_string())
            .env("NO_PROMETHEUS", "true")
            .env("DATABASE_HOST", "127.0.0.1")
            .env("DATABASE_PORT", containers.postgres_port.to_string())
            .env("DATABASE_NAME", POSTGRES_DATABASE)
            .env("DATABASE_USER", POSTGRES_USER)
            .env("DATABASE_PASSWORD", POSTGRES_PASSWORD)
            .env(
                "REDIS_URL",
                format!("redis://127.0.0.1:{}", containers.redis_port),
            )
            .env("AUTHENTICATOR_ISSUER_URL", issuer)
            .env("AUTHENTICATOR_CLIENT_ID", "webapp")
            .env("AUTHENTICATOR_CLIENT_SECRET", "webapp-secret")
            .env("AUTHENTICATOR_REDIRECT_URL", KEYCLOAK_REDIRECT_URL)
            .env("STRIPE_SECRET_KEY", STRIPE_SECRET_KEY)
            .env("STRIPE_WEBHOOK_SECRET", STRIPE_WEBHOOK_SECRET)
            .env(
                "STRIPE_BASE_URL",
                format!("http://127.0.0.1:{}", containers.stripe_mock_port),
            )
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn()
            .expect("failed to start the backend binary");

        let backend = Self {
            _process: process,
            base_url: format!("http://127.0.0.1:{port}"),
        };
        backend.wait_until_ready().await;
        backend
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn wait_until_ready(&self) {
        let client = reqwest::Client::new();
        let deadline = tokio::time::Instant::now() + STARTUP_TIMEOUT;
        loop {
            let answer = client.get(self.url("/api/ping")).send().await;
            if answer.is_ok_and(|response| response.status().is_success()) {
                return;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the backend did not answer /api/ping within {STARTUP_TIMEOUT:?}"
            );
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("no free port")
        .local_addr()
        .expect("no local address")
        .port()
}
