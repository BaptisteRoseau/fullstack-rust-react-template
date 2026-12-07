use std::time::Duration;

use crate::error::PaymentError;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub fn http_client() -> Result<reqwest::Client, PaymentError> {
    reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| PaymentError::Config(error.to_string()))
}

/// The error of an HTTP status that carries no more precise provider code.
pub fn status_error(status: u16, message: String) -> PaymentError {
    match status {
        401 | 403 => PaymentError::Config("the provider refused the key".to_owned()),
        404 => PaymentError::NotFound(message),
        400 | 409 | 422 => PaymentError::InvalidState(message),
        429 => PaymentError::RateLimited(None),
        500..=599 => PaymentError::Unavailable,
        _ => PaymentError::Provider(message),
    }
}

/// Sends a request and reads its JSON answer. An empty answer reads as `null`.
#[cfg(any(
    feature = "paypal",
    feature = "adyen",
    feature = "mollie",
    feature = "paddle"
))]
pub async fn read_json<T: serde::de::DeserializeOwned>(
    request: reqwest::RequestBuilder,
) -> Result<T, PaymentError> {
    let response = request
        .send()
        .await
        .map_err(|_| PaymentError::Unavailable)?;
    let status = response.status();
    let bytes = response
        .bytes()
        .await
        .map_err(|_| PaymentError::Unavailable)?;
    if !status.is_success() {
        let body = String::from_utf8_lossy(&bytes);
        let message = crate::error::sanitize_provider_message(
            &body.chars().take(300).collect::<String>(),
        );
        return Err(status_error(status.as_u16(), message));
    }
    let body: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
    serde_json::from_slice(body)
        .map_err(|_| PaymentError::Provider("unexpected provider response".to_owned()))
}

/// For providers that need two ids to reach a subscription.
#[cfg(any(feature = "mollie", feature = "systempay"))]
pub fn composite_subscription(owner: &str, id: &str) -> crate::ids::SubscriptionId {
    crate::ids::SubscriptionId::new(format!("{owner}--{id}"))
}

#[cfg(any(feature = "mollie", feature = "systempay"))]
pub fn split_subscription(
    id: &crate::ids::SubscriptionId,
) -> Result<(&str, &str), PaymentError> {
    let (owner, subscription) = id
        .as_str()
        .split_once("--")
        .ok_or_else(|| PaymentError::NotFound(format!("subscription {id}")))?;
    Ok((super::segment(owner)?, super::segment(subscription)?))
}

test_utils::tests_file!("_tests/test_http.rs");
