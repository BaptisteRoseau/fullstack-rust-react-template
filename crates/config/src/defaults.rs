use std::net::{IpAddr, Ipv4Addr};

pub(crate) const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
pub(crate) const DEFAULT_PORT: u16 = 8080;

pub(crate) const DEFAULT_SWAGGER_UI_PATH: &str = "/v1/docs/swagger-ui";
pub(crate) const DEFAULT_OPENAPI_PATH: &str = "/v1/docs/openapi.json";

pub(crate) const DEFAULT_PROMETHEUS_IP: IpAddr = LOCALHOST;
pub(crate) const DEFAULT_PROMETHEUS_PORT: u16 = 9100;
pub(crate) const DEFAULT_PROMETHEUS_PATH: &str = "/metrics";

pub(crate) const DEFAULT_DATABASE_HOST: &str = "127.0.0.1";
pub(crate) const DEFAULT_DATABASE_PORT: u16 = 5432;
pub(crate) const DEFAULT_DATABASE_NAME: &str = "backend";
pub(crate) const DEFAULT_DATABASE_USER: &str = "backend";
pub(crate) const DEFAULT_DATABASE_PASSWORD: &str = "password";

pub(crate) const DEFAULT_S3_URL: &str = "http://127.0.0.1:9000";
pub(crate) const DEFAULT_S3_USER: &str = "backend";
pub(crate) const DEFAULT_S3_PASSWORD: &str = "password";

pub(crate) const DEFAULT_REDIS_URL: &str = "redis://127.0.0.1:6379";

pub(crate) const DEFAULT_API_TIMEOUT_SEC: u16 = 20;

pub(crate) const DEFAULT_RATE_LIMITER_REFRESH_PER_SECOND: u64 = 1;
pub(crate) const DEFAULT_RATE_LIMITER_BURST_SIZE: u32 = 100;

pub(crate) const DEFAULT_CONFIG_FILE_PATH: &str = ".config.yaml";

pub(crate) const DEFAULT_AUTHENTICATOR_AUDIENCES: &str = "backend";

// Authenticator: JWT/API-key validation + OAuth Backend-for-Frontend (Authorization
// Code + PKCE), both derived from the same Keycloak realm (from
// docker-compose.authentication.yml: port 8090 → 8080).
pub(crate) const DEFAULT_AUTHENTICATOR_ISSUER_URL: &str =
    "http://localhost:8090/realms/app";
pub(crate) const DEFAULT_AUTHENTICATOR_CLIENT_ID: &str = "webapp";
// Dev-only secret; matches the `webapp` client in the imported realm. Override in production.
pub(crate) const DEFAULT_AUTHENTICATOR_CLIENT_SECRET: &str = "webapp-secret";
pub(crate) const DEFAULT_AUTHENTICATOR_REDIRECT_URL: &str =
    "http://localhost:8080/api/auth/callback";
pub(crate) const DEFAULT_FRONTEND_URL: &str = "http://localhost:3000";
pub(crate) const DEFAULT_COOKIE_SECURE: bool = false;

// MCP (Model Context Protocol) Streamable HTTP endpoint, mounted by the api crate.
pub(crate) const DEFAULT_MCP_PATH: &str = "/mcp";
// Loopback only, matching rmcp's own default: the `Host` allow list is what stops a
// browser page on another origin from driving this endpoint through DNS rebinding.
// A deployment answering on a real domain must list it here.
pub(crate) const DEFAULT_MCP_ALLOWED_HOSTS: &str = "localhost,127.0.0.1,::1";
pub(crate) const DEFAULT_MCP_SERVER_NAME: &str = "backend";
pub(crate) const DEFAULT_MCP_SERVER_INSTRUCTIONS: &str = "Tools exposed by the backend of this application. \
Every tool answers from the application's own data; none of them reach the public internet.";

// Stripe. The dummy key has the shape of a test key so the backend starts, and Stripe refuses it:
// every payment call fails until a real key is set. Override it with STRIPE_SECRET_KEY.
pub(crate) const DEFAULT_STRIPE_SECRET_KEY: &str = "sk_test_dummy_key_replace_me";
// Empty on purpose: a known default would let anyone forge a payment notification.
pub(crate) const DEFAULT_STRIPE_WEBHOOK_SECRET: &str = "";
pub(crate) const DEFAULT_STRIPE_LIVE_MODE: bool = false;
pub(crate) const DEFAULT_PAYMENT_MAX_MINOR_UNITS: i64 = 1_000_000;
// Empty means the official Stripe API. Set it to a Stripe-compatible server, such as stripe-mock.
pub(crate) const DEFAULT_STRIPE_BASE_URL: &str = "";
