#![forbid(unsafe_code)]

mod payment;
mod subscriptions;
#[cfg(any(
    feature = "stripe",
    feature = "paypal",
    feature = "adyen",
    feature = "mollie",
    feature = "paddle",
    feature = "systempay"
))]
mod support;

pub mod backends;
pub mod error;
pub mod ids;
pub mod money;
pub mod types;

pub use error::PaymentError;
pub use payment::PaymentProvider;
pub use subscriptions::Subscriptions;
