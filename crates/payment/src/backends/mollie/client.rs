use reqwest::{Method, RequestBuilder};
use secrecy::{ExposeSecret, SecretString};
use url::Url;

use crate::error::PaymentError;
use crate::support::http_client;

const DEFAULT_BASE_URL: &str = "https://api.mollie.com/v2";

pub struct MollieSettings {
    pub api_key: SecretString,
    pub live_mode: bool,
    /// Where Mollie sends its notifications. It is set on each payment.
    pub notification_url: Url,
    pub max_minor_units: i64,
    pub base_url: Option<String>,
}

pub struct Mollie {
    api_key: SecretString,
    pub(super) notification_url: Url,
    pub(super) max_minor_units: i64,
    base_url: String,
    http: reqwest::Client,
}

impl Mollie {
    pub fn new(settings: MollieSettings) -> Result<Self, PaymentError> {
        let expected = if settings.live_mode { "live_" } else { "test_" };
        if !settings.api_key.expose_secret().starts_with(expected) {
            return Err(PaymentError::Config(format!(
                "the Mollie key must start with `{expected}`"
            )));
        }
        Ok(Self {
            api_key: settings.api_key,
            notification_url: settings.notification_url,
            max_minor_units: settings.max_minor_units,
            base_url: settings
                .base_url
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned()),
            http: http_client()?,
        })
    }

    pub(super) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}/{path}", self.base_url))
            .bearer_auth(self.api_key.expose_secret())
    }
}
