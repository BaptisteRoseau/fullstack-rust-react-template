#![forbid(unsafe_code)]

mod payment;

pub mod backends;
pub mod error;
pub mod ids;
pub mod money;
pub mod traits;
pub mod types;

#[cfg(feature = "test-utils")]
pub mod testing;

pub use error::PaymentError;
pub use payment::PaymentGateway;
