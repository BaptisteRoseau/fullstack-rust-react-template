use std::time::Duration;

use crate::money::MoneyError;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PaymentError {
    #[error("Invalid amount: {0}")]
    Money(#[from] MoneyError),
    #[error("Amount must be positive")]
    NonPositiveAmount,
    #[error("Amount above the configured maximum")]
    AmountTooLarge,
    #[error("Unsupported currency: {0}")]
    UnsupportedCurrency(String),
    #[error("Invalid metadata: {0}")]
    InvalidMetadata(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Card declined: {0:?}")]
    CardDeclined(DeclineCode),
    #[error("Authentication required")]
    AuthenticationRequired,
    #[error("Idempotency key reused with different parameters")]
    IdempotencyConflict,
    #[error("Invalid webhook signature")]
    InvalidSignature,
    #[error("Webhook timestamp outside the tolerance")]
    StaleWebhook,
    #[error("Rate limited, retry after {0:?}")]
    RateLimited(Option<Duration>),
    #[error("Invalid state: {0}")]
    InvalidState(String),
    #[error("Provider is unavailable")]
    Unavailable,
    #[error("Provider error: {0}")]
    Provider(String),
    #[error("Configuration error: {0}")]
    Config(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeclineCode {
    InsufficientFunds,
    ExpiredCard,
    IncorrectCvc,
    LostOrStolen,
    Generic,
    Other(String),
}

const SECRET_PREFIXES: [&str; 4] = ["sk_", "rk_", "whsec_", "pk_"];

/// Replaces every word that looks like a provider key with `[redacted]`.
pub fn sanitize_provider_message(message: &str) -> String {
    message
        .split_whitespace()
        .map(|word| {
            let is_secret = SECRET_PREFIXES.iter().any(|prefix| word.contains(prefix));
            if is_secret { "[redacted]" } else { word }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

test_utils::tests_file!("_tests/test_error.rs");
