use reqwest::{Method, RequestBuilder};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::PaymentError;
use crate::support::{http_client, read_json};

const LIVE_BASE_URL: &str = "https://api.paddle.com";
const SANDBOX_BASE_URL: &str = "https://sandbox-api.paddle.com";

pub struct PaddleSettings {
    pub api_key: SecretString,
    pub webhook_secret: Option<SecretString>,
    pub live_mode: bool,
    /// Paddle's category of what is sold, such as `saas` or `standard`.
    pub tax_category: String,
    pub max_minor_units: i64,
    pub base_url: Option<String>,
}

pub struct Paddle {
    api_key: SecretString,
    pub(super) webhook_secret: Option<SecretString>,
    pub(super) tax_category: String,
    pub(super) max_minor_units: i64,
    base_url: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
pub(super) struct Envelope<T> {
    pub data: T,
    pub meta: Option<Meta>,
}

#[derive(Deserialize)]
pub(super) struct Meta {
    pub pagination: Option<Pagination>,
}

#[derive(Deserialize)]
pub(super) struct Pagination {
    pub has_more: bool,
}

impl Paddle {
    pub fn new(settings: PaddleSettings) -> Result<Self, PaymentError> {
        let default_url = if settings.live_mode {
            LIVE_BASE_URL
        } else {
            SANDBOX_BASE_URL
        };
        Ok(Self {
            api_key: settings.api_key,
            webhook_secret: settings.webhook_secret,
            tax_category: settings.tax_category,
            max_minor_units: settings.max_minor_units,
            base_url: settings.base_url.unwrap_or_else(|| default_url.to_owned()),
            http: http_client()?,
        })
    }

    pub(super) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}/{path}", self.base_url))
            .bearer_auth(self.api_key.expose_secret())
    }

    pub(super) async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: Value,
    ) -> Result<T, PaymentError> {
        let request = self
            .request(Method::POST, path)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string());
        let envelope: Envelope<T> = read_json(request).await?;
        Ok(envelope.data)
    }

    pub(super) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<T, PaymentError> {
        let envelope: Envelope<T> = read_json(self.request(Method::GET, path)).await?;
        Ok(envelope.data)
    }
}
