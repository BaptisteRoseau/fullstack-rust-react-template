use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use stripe::StripeError;
use stripe_shared::{ApiErrorsCode, ApiErrorsType};
use stripe_types::Currency as StripeCurrency;

use crate::error::{DeclineCode, PaymentError, sanitize_provider_message};
use crate::money::{Money, iso};
use crate::types::{CardBrand, Metadata};

pub fn currency_to_stripe(
    currency: &iso::Currency,
) -> Result<StripeCurrency, PaymentError> {
    let code = currency.iso_alpha_code.to_lowercase();
    StripeCurrency::from_str(&code).map_err(|_| {
        PaymentError::UnsupportedCurrency(currency.iso_alpha_code.to_owned())
    })
}

pub fn money_from_stripe(
    minor_units: i64,
    currency: &StripeCurrency,
) -> Result<Money, PaymentError> {
    let code = currency.to_string().to_uppercase();
    let iso_currency = iso::find(&code).ok_or(PaymentError::UnsupportedCurrency(code))?;
    Ok(Money::try_from_minor(minor_units, iso_currency)?)
}

pub fn chargeable_minor_units(
    amount: &Money,
    max_minor_units: i64,
) -> Result<i64, PaymentError> {
    if !amount.is_positive() {
        return Err(PaymentError::NonPositiveAmount);
    }
    let minor_units = amount.try_to_minor_units()?;
    if minor_units > max_minor_units {
        return Err(PaymentError::AmountTooLarge);
    }
    Ok(minor_units)
}

pub fn timestamp(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap_or_default()
}

pub fn metadata_to_stripe(metadata: &Metadata) -> Option<HashMap<String, String>> {
    if metadata.entries().is_empty() {
        return None;
    }
    Some(
        metadata
            .entries()
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}

pub fn metadata_from_stripe(metadata: Option<&HashMap<String, String>>) -> Metadata {
    let entries = metadata.map(|map| {
        map.iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    });
    Metadata::new(entries.unwrap_or_default()).unwrap_or_default()
}

pub fn card_brand(brand: &str) -> CardBrand {
    match brand {
        "visa" => CardBrand::Visa,
        "mastercard" => CardBrand::Mastercard,
        "amex" => CardBrand::Amex,
        "discover" => CardBrand::Discover,
        _ => CardBrand::Other,
    }
}

pub fn decline_code(code: Option<&str>) -> DeclineCode {
    match code {
        Some("insufficient_funds") => DeclineCode::InsufficientFunds,
        Some("expired_card") => DeclineCode::ExpiredCard,
        Some("incorrect_cvc") => DeclineCode::IncorrectCvc,
        Some("lost_card" | "stolen_card") => DeclineCode::LostOrStolen,
        Some("generic_decline") | None => DeclineCode::Generic,
        Some(other) => DeclineCode::Other(other.to_owned()),
    }
}

pub fn map_error(error: StripeError) -> PaymentError {
    match error {
        StripeError::Stripe(api_error, status) => {
            let message = sanitize_provider_message(
                api_error.message.as_deref().unwrap_or("no message"),
            );
            match (&api_error.type_, &api_error.code, status) {
                (_, _, 429) => PaymentError::RateLimited(None),
                (ApiErrorsType::IdempotencyError, _, _) => {
                    PaymentError::IdempotencyConflict
                }
                (
                    ApiErrorsType::CardError,
                    Some(ApiErrorsCode::AuthenticationRequired),
                    _,
                ) => PaymentError::AuthenticationRequired,
                (ApiErrorsType::CardError, _, _) => PaymentError::CardDeclined(
                    decline_code(api_error.decline_code.as_deref()),
                ),
                (_, Some(ApiErrorsCode::ResourceMissing), _) | (_, _, 404) => {
                    PaymentError::NotFound(message)
                }
                (ApiErrorsType::InvalidRequestError, _, _) => {
                    PaymentError::InvalidState(message)
                }
                (_, _, 500..=599) => PaymentError::Unavailable,
                _ => PaymentError::Provider(message),
            }
        }
        StripeError::ClientError(_) | StripeError::Timeout => PaymentError::Unavailable,
        StripeError::JSONDeserialize(_) => {
            PaymentError::Provider("unexpected provider response".to_owned())
        }
        StripeError::ConfigError(message) => {
            PaymentError::Config(sanitize_provider_message(&message))
        }
    }
}

test_utils::tests_file!("_tests/test_mapping.rs");
