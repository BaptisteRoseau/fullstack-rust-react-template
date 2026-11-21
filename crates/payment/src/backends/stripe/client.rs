use std::time::Duration;

use secrecy::{ExposeSecret, SecretString};
use stripe::{Client, ClientBuilder, IdempotencyKey, RequestStrategy};

use crate::error::PaymentError;
use crate::ids;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const LIVE_KEY_PREFIXES: [&str; 2] = ["sk_live_", "rk_live_"];
const TEST_KEY_PREFIXES: [&str; 2] = ["sk_test_", "rk_test_"];

pub struct StripeSettings {
    pub secret_key: SecretString,
    pub webhook_secret: Option<SecretString>,
    pub live_mode: bool,
    pub max_minor_units: i64,
    pub base_url: Option<String>,
}

pub struct Stripe {
    pub(super) client: Client,
    pub(super) webhook_secret: Option<SecretString>,
    pub(super) max_minor_units: i64,
    pub(super) http: reqwest::Client,
}

impl Stripe {
    pub fn new(settings: StripeSettings) -> Result<Self, PaymentError> {
        check_key_matches_mode(settings.secret_key.expose_secret(), settings.live_mode)?;
        ensure_crypto_provider();

        let mut builder = ClientBuilder::new(settings.secret_key.expose_secret())
            .request_strategy(RequestStrategy::Once)
            .timeout(REQUEST_TIMEOUT);
        if let Some(base_url) = settings.base_url {
            builder = builder.url(base_url);
        }
        let client = builder
            .build()
            .map_err(|error| PaymentError::Config(error.to_string()))?;
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| PaymentError::Config(error.to_string()))?;

        Ok(Self {
            client,
            webhook_secret: settings.webhook_secret,
            max_minor_units: settings.max_minor_units,
            http,
        })
    }
}

/// `rustls` panics at the first TLS client when several crypto providers are compiled in and
/// none is the default. A binary linking `sqlx` and an exporter has several, so pick `ring`
/// unless the application already chose.
fn ensure_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

fn check_key_matches_mode(key: &str, live_mode: bool) -> Result<(), PaymentError> {
    let (expected, wrong, mode) = if live_mode {
        (LIVE_KEY_PREFIXES, TEST_KEY_PREFIXES, "live")
    } else {
        (TEST_KEY_PREFIXES, LIVE_KEY_PREFIXES, "test")
    };
    if expected.iter().any(|prefix| key.starts_with(prefix)) {
        return Ok(());
    }
    let reason = if wrong.iter().any(|prefix| key.starts_with(prefix)) {
        format!("the Stripe key does not belong to {mode} mode")
    } else {
        "the Stripe key must be a secret or restricted key".to_owned()
    };
    Err(PaymentError::Config(reason))
}

pub(super) fn strategy(
    key: &ids::IdempotencyKey,
) -> Result<RequestStrategy, PaymentError> {
    strategy_for(key.as_str())
}

pub(super) fn strategy_for(key: &str) -> Result<RequestStrategy, PaymentError> {
    let key = IdempotencyKey::new(key)
        .map_err(|error| PaymentError::Config(error.to_string()))?;
    Ok(RequestStrategy::Idempotent(key))
}

test_utils::tests_file!("_tests/test_client.rs");
