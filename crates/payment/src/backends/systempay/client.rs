use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{DeclineCode, PaymentError, sanitize_provider_message};
use crate::support::{http_client, status_error};

const DEFAULT_BASE_URL: &str = "https://api.systempay.fr/api-payment";
const LIVE_PASSWORD_PREFIX: &str = "prodpassword_";
const TEST_PASSWORD_PREFIX: &str = "testpassword_";

pub struct SystemPaySettings {
    pub shop_id: String,
    pub password: SecretString,
    pub live_mode: bool,
    pub max_minor_units: i64,
    pub base_url: Option<String>,
}

pub struct SystemPay {
    shop_id: String,
    pub(super) password: SecretString,
    pub(super) max_minor_units: i64,
    base_url: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct Envelope {
    status: String,
    answer: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Failure {
    error_code: String,
    error_message: Option<String>,
}

impl SystemPay {
    pub fn new(settings: SystemPaySettings) -> Result<Self, PaymentError> {
        let expected = if settings.live_mode {
            LIVE_PASSWORD_PREFIX
        } else {
            TEST_PASSWORD_PREFIX
        };
        if !settings.password.expose_secret().starts_with(expected) {
            return Err(PaymentError::Config(format!(
                "the SystemPay password must start with `{expected}`"
            )));
        }
        Ok(Self {
            shop_id: settings.shop_id,
            password: settings.password,
            max_minor_units: settings.max_minor_units,
            base_url: settings
                .base_url
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned()),
            http: http_client()?,
        })
    }

    pub(super) async fn call<T: DeserializeOwned>(
        &self,
        service: &str,
        body: Value,
    ) -> Result<T, PaymentError> {
        let response = self
            .http
            .post(format!("{}/V4/{service}", self.base_url))
            .basic_auth(&self.shop_id, Some(self.password.expose_secret()))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(|_| PaymentError::Unavailable)?;
        let status = response.status().as_u16();
        let bytes = response
            .bytes()
            .await
            .map_err(|_| PaymentError::Unavailable)?;
        let Ok(envelope) = serde_json::from_slice::<Envelope>(&bytes) else {
            return Err(status_error(status, "unreadable response".to_owned()));
        };
        read_answer(envelope)
    }
}

fn read_answer<T: DeserializeOwned>(envelope: Envelope) -> Result<T, PaymentError> {
    let unexpected =
        |_| PaymentError::Provider("unexpected provider response".to_owned());
    if envelope.status == "SUCCESS" {
        return serde_json::from_value(envelope.answer).map_err(unexpected);
    }
    let failure: Failure = serde_json::from_value(envelope.answer).map_err(unexpected)?;
    Err(map_error(
        &failure.error_code,
        failure.error_message.as_deref().unwrap_or("no message"),
    ))
}

fn map_error(code: &str, message: &str) -> PaymentError {
    let message = sanitize_provider_message(&format!("{code} {message}"));
    match code {
        "INT_905" => PaymentError::Config("the provider refused the key".to_owned()),
        "PSP_030" | "PSP_031" | "PSP_561" | "PSP_607" => PaymentError::NotFound(message),
        "ACQ_001" => PaymentError::CardDeclined(DeclineCode::Generic),
        _ => PaymentError::Provider(message),
    }
}

test_utils::tests_file!("_tests/test_client.rs");
