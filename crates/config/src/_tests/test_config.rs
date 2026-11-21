//TODO: Config priority: default->file->env->cli
//TODO: CliConfig merging priority: self->other
use super::*;
use clap::Parser;
use secrecy::ExposeSecret;
use std::net::{IpAddr, Ipv4Addr};

impl Default for CliConfig {
    fn default() -> Self {
        CliConfig {
            config: None,
            debug: false,
            log_json: false,
            ip: LOCALHOST,
            port: DEFAULT_PORT,
            s3_url: DEFAULT_S3_URL.to_string(),
            s3_user: DEFAULT_S3_USER.to_string(),
            s3_password: DEFAULT_S3_PASSWORD.to_string(),
            redis_url: DEFAULT_REDIS_URL.to_string(),
            database_host: DEFAULT_DATABASE_HOST.to_string(),
            database_port: DEFAULT_DATABASE_PORT,
            database_name: DEFAULT_DATABASE_NAME.to_string(),
            database_user: DEFAULT_DATABASE_USER.to_string(),
            database_password: DEFAULT_DATABASE_PASSWORD.to_string(),
            prometheus_ip: DEFAULT_PROMETHEUS_IP,
            prometheus_port: DEFAULT_PROMETHEUS_PORT,
            prometheus_path: DEFAULT_PROMETHEUS_PATH.to_string(),
            api_timeout_sec: DEFAULT_API_TIMEOUT_SEC,
            rate_limiter_refresh_per_second: DEFAULT_RATE_LIMITER_REFRESH_PER_SECOND,
            rate_limiter_burst_size: DEFAULT_RATE_LIMITER_BURST_SIZE,
            no_prometheus: false,
            swagger_ui_path: DEFAULT_SWAGGER_UI_PATH.to_string(),
            swagger_openapi_path: DEFAULT_OPENAPI_PATH.to_string(),
            no_swagger: false,
            authenticator_audiences: DEFAULT_AUTHENTICATOR_AUDIENCES.to_string(),
            authenticator_issuer_url: DEFAULT_AUTHENTICATOR_ISSUER_URL.to_string(),
            authenticator_client_id: DEFAULT_AUTHENTICATOR_CLIENT_ID.to_string(),
            authenticator_client_secret: DEFAULT_AUTHENTICATOR_CLIENT_SECRET.to_string(),
            authenticator_redirect_url: DEFAULT_AUTHENTICATOR_REDIRECT_URL.to_string(),
            frontend_url: DEFAULT_FRONTEND_URL.to_string(),
            cookie_secure: DEFAULT_COOKIE_SECURE,
            mcp_path: DEFAULT_MCP_PATH.to_string(),
            mcp_allowed_hosts: DEFAULT_MCP_ALLOWED_HOSTS.to_string(),
            mcp_server_name: DEFAULT_MCP_SERVER_NAME.to_string(),
            mcp_server_instructions: DEFAULT_MCP_SERVER_INSTRUCTIONS.to_string(),
            no_mcp_json_response: false,
            no_mcp: false,
            stripe_secret_key: DEFAULT_STRIPE_SECRET_KEY.to_string(),
            stripe_webhook_secret: DEFAULT_STRIPE_WEBHOOK_SECRET.to_string(),
            stripe_live_mode: DEFAULT_STRIPE_LIVE_MODE,
            stripe_base_url: DEFAULT_STRIPE_BASE_URL.to_string(),
            payment_max_minor_units: DEFAULT_PAYMENT_MAX_MINOR_UNITS,
        }
    }
}

#[test]
fn test_validate_ignore_swagger_config() {
    let mut cli_config = CliConfig::default();
    cli_config.no_swagger = true;

    let result = Config::validate(&cli_config);
    let config = Config::try_from(cli_config);

    assert!(result.is_ok());
    assert!(config.is_ok());
    assert!(config.unwrap().swagger.is_none());
}

#[test]
fn test_validate_ignore_prometheus_config() {
    let mut cli_config = CliConfig::default();
    cli_config.no_prometheus = true;
    cli_config.prometheus_ip = IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1));
    cli_config.prometheus_port = 9091;

    let result = Config::validate(&cli_config);
    let config = Config::try_from(cli_config);

    assert!(result.is_ok());
    assert!(config.is_ok());
    assert!(config.unwrap().prometheus.is_none());
}

#[test]
fn test_validate_ignore_mcp_config() {
    let mut cli_config = CliConfig::default();
    cli_config.no_mcp = true;
    cli_config.mcp_path = "/somewhere-else".to_string();

    let result = Config::validate(&cli_config);
    let config = Config::try_from(cli_config);

    assert!(result.is_ok(), "validate rejected a disabled MCP server: {result:?}");
    let config = config.expect("building a Config with the MCP server disabled");
    assert!(
        config.mcp.is_none(),
        "expected no McpConfig when --no-mcp is set, got {:?}",
        config.mcp
    );
}

#[test]
fn test_mcp_allowed_hosts_are_split_on_commas() {
    let mut cli_config = CliConfig::default();
    cli_config.mcp_allowed_hosts = "localhost, api.example.com ,".to_string();

    let config = Config::try_from(cli_config).expect("building a Config with an MCP server");
    let mcp = config.mcp.expect("the MCP server is enabled by default");

    assert_eq!(
        mcp.allowed_hosts,
        vec!["localhost".to_string(), "api.example.com".to_string()],
        "empty and padded entries should be dropped, got {:?}",
        mcp.allowed_hosts
    );
}

#[test]
fn test_mcp_flags_are_exposed_on_the_command_line() {
    let cli_config = CliConfig::try_parse_from([
        "backend",
        "--mcp-path",
        "/tools",
        "--mcp-allowed-hosts",
        "api.example.com",
        "--no-mcp-json-response",
    ])
    .expect("the MCP flags should be accepted by the parser");

    let config = Config::try_from(cli_config).expect("building a Config");
    let mcp = config.mcp.expect("the MCP server is enabled by default");

    assert_eq!(mcp.path, "/tools", "--mcp-path did not reach Config, got {}", mcp.path);
    assert_eq!(
        mcp.allowed_hosts,
        vec!["api.example.com".to_string()],
        "--mcp-allowed-hosts did not reach Config, got {:?}",
        mcp.allowed_hosts
    );
    assert!(
        !mcp.json_response,
        "--no-mcp-json-response did not reach Config, got {}",
        mcp.json_response
    );
}

#[test]
fn test_stripe_defaults_to_a_dummy_key_and_no_webhook_secret() {
    let config = Config::try_from(CliConfig::default()).expect("building a Config");

    assert_eq!(
        config.stripe.secret_key.expose_secret(),
        DEFAULT_STRIPE_SECRET_KEY,
        "the Stripe key should fall back to the dummy key"
    );
    assert!(
        config.stripe.webhook_secret.is_none(),
        "an empty webhook secret should turn the endpoint off, got {:?}",
        config.stripe.webhook_secret
    );
}

#[test]
fn test_stripe_flags_are_exposed_on_the_command_line() {
    let cli_config = CliConfig::try_parse_from([
        "backend",
        "--stripe-secret-key",
        "sk_test_abc123",
        "--stripe-webhook-secret",
        "whsec_abc123",
        "--payment-max-minor-units",
        "5000",
    ])
    .expect("the Stripe flags should be accepted by the parser");

    let config = Config::try_from(cli_config).expect("building a Config");

    assert_eq!(
        config.stripe.secret_key.expose_secret(),
        "sk_test_abc123",
        "--stripe-secret-key did not reach Config"
    );
    assert_eq!(
        config.stripe.webhook_secret.as_ref().map(|secret| secret.expose_secret()),
        Some("whsec_abc123"),
        "--stripe-webhook-secret did not reach Config"
    );
    assert_eq!(
        config.stripe.max_minor_units, 5000,
        "--payment-max-minor-units did not reach Config, got {}",
        config.stripe.max_minor_units
    );
}

#[test]
fn test_stripe_dummy_key_is_refused_in_live_mode() {
    let mut cli_config = CliConfig::default();
    cli_config.stripe_live_mode = true;

    let result = Config::try_from(cli_config);

    assert!(
        matches!(result, Err(ConfigParsingError::DummyStripeKeyInLiveMode)),
        "the dummy key must not run in live mode, got {result:?}"
    );
}

#[test]
fn test_stripe_config_never_prints_the_key() {
    let mut cli_config = CliConfig::default();
    cli_config.stripe_secret_key = "sk_test_supersecret".to_string();

    let config = Config::try_from(cli_config).expect("building a Config");
    let printed = format!("{config:?}");

    assert!(
        !printed.contains("supersecret"),
        "the debug output leaked the key: {printed}"
    );
}

#[test]
fn test_stripe_base_url_is_off_by_default_and_set_by_flag() {
    let default = Config::try_from(CliConfig::default()).expect("building a Config");
    let mut cli_config = CliConfig::default();
    cli_config.stripe_base_url = "http://stripe-mock:12111".to_string();
    let custom = Config::try_from(cli_config).expect("building a Config");

    assert_eq!(default.stripe.base_url, None, "an empty URL must mean the real API");
    assert_eq!(
        custom.stripe.base_url.as_deref(),
        Some("http://stripe-mock:12111"),
        "the base URL did not reach Config"
    );
}

#[test]
fn test_stripe_base_url_is_refused_in_live_mode() {
    let mut cli_config = CliConfig::default();
    cli_config.stripe_live_mode = true;
    cli_config.stripe_secret_key = "sk_live_abc".to_string();
    cli_config.stripe_base_url = "http://evil.example".to_string();

    let result = Config::try_from(cli_config);

    assert!(
        matches!(result, Err(ConfigParsingError::StripeBaseUrlInLiveMode)),
        "a live key must not be sent to another server, got {result:?}"
    );
}
