use reqwest::{Method, RequestBuilder};
use secrecy::{ExposeSecret, SecretString};

use crate::error::PaymentError;
use crate::support::http_client;

const TEST_BASE_URL: &str = "https://checkout-test.adyen.com/v72";

pub struct AdyenSettings {
    pub api_key: SecretString,
    pub merchant_account: String,
    /// The hexadecimal HMAC key of the standard webhook.
    pub hmac_key: Option<SecretString>,
    pub live_mode: bool,
    pub max_minor_units: i64,
    /// Required in live mode, where each company has its own address.
    pub base_url: Option<String>,
}

pub struct Adyen {
    api_key: SecretString,
    pub(super) merchant_account: String,
    pub(super) hmac_key: Option<SecretString>,
    pub(super) max_minor_units: i64,
    base_url: String,
    http: reqwest::Client,
}

impl Adyen {
    pub fn new(settings: AdyenSettings) -> Result<Self, PaymentError> {
        let base_url = match settings.base_url {
            Some(url) => url,
            None if !settings.live_mode => TEST_BASE_URL.to_owned(),
            None => {
                return Err(PaymentError::Config(
                    "live mode needs the live address of the company".to_owned(),
                ));
            }
        };
        Ok(Self {
            api_key: settings.api_key,
            merchant_account: settings.merchant_account,
            hmac_key: settings.hmac_key,
            max_minor_units: settings.max_minor_units,
            base_url,
            http: http_client()?,
        })
    }

    pub(super) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}/{path}", self.base_url))
            .header("x-API-key", self.api_key.expose_secret())
    }
}
