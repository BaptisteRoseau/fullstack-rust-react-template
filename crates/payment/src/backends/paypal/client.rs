use reqwest::{Method, RequestBuilder};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::PaymentError;
use crate::support::{http_client, read_json};

const LIVE_BASE_URL: &str = "https://api-m.paypal.com";
const SANDBOX_BASE_URL: &str = "https://api-m.sandbox.paypal.com";

pub struct PayPalSettings {
    pub client_id: String,
    pub client_secret: SecretString,
    /// The id PayPal gave the webhook, needed to verify its notifications.
    pub webhook_id: Option<String>,
    /// A monthly plan of the PayPal catalog, whose price each checkout replaces.
    pub monthly_plan_id: Option<String>,
    pub live_mode: bool,
    pub max_minor_units: i64,
    pub base_url: Option<String>,
}

pub struct PayPal {
    client_id: String,
    client_secret: SecretString,
    pub(super) webhook_id: Option<String>,
    pub(super) monthly_plan_id: Option<String>,
    pub(super) max_minor_units: i64,
    base_url: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
}

impl PayPal {
    pub fn new(settings: PayPalSettings) -> Result<Self, PaymentError> {
        let default_url = if settings.live_mode {
            LIVE_BASE_URL
        } else {
            SANDBOX_BASE_URL
        };
        Ok(Self {
            client_id: settings.client_id,
            client_secret: settings.client_secret,
            webhook_id: settings.webhook_id,
            monthly_plan_id: settings.monthly_plan_id,
            max_minor_units: settings.max_minor_units,
            base_url: settings.base_url.unwrap_or_else(|| default_url.to_owned()),
            http: http_client()?,
        })
    }

    /// Asks for a new access token on every call, which keeps the backend without state.
    pub(super) async fn request(
        &self,
        method: Method,
        path: &str,
    ) -> Result<RequestBuilder, PaymentError> {
        let token: AccessToken = read_json(
            self.http
                .post(format!("{}/v1/oauth2/token", self.base_url))
                .basic_auth(&self.client_id, Some(self.client_secret.expose_secret()))
                .header(
                    reqwest::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .body("grant_type=client_credentials"),
        )
        .await?;
        Ok(self
            .http
            .request(method, format!("{}/{path}", self.base_url))
            .bearer_auth(token.access_token))
    }

    pub(super) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<T, PaymentError> {
        read_json(self.request(Method::GET, path).await?).await
    }

    pub(super) async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        key: Option<String>,
        body: String,
    ) -> Result<T, PaymentError> {
        let mut request = self
            .request(Method::POST, path)
            .await?
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header("Prefer", "return=representation")
            .body(body);
        if let Some(key) = key {
            request = request.header("PayPal-Request-Id", key);
        }
        read_json(request).await
    }

    pub(super) async fn post_json<T: DeserializeOwned>(
        &self,
        path: &str,
        key: Option<String>,
        body: Value,
    ) -> Result<T, PaymentError> {
        self.post(path, key, body.to_string()).await
    }
}
