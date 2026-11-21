use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::PaymentError;

const MAX_ID_LENGTH: usize = 255;

fn is_well_formed(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID_LENGTH
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

macro_rules! provider_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            /// Builds an id received from outside. Letters, digits and `_` only, so the value
            /// cannot change the path of a provider request.
            pub fn parse(value: &str) -> Result<Self, PaymentError> {
                if !is_well_formed(value) {
                    return Err(PaymentError::NotFound(stringify!($name).to_owned()));
                }
                Ok(Self(value.to_owned()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

provider_id!(CustomerId);
provider_id!(PaymentId);
provider_id!(PaymentMethodId);
provider_id!(SubscriptionId);
provider_id!(PlanId);
provider_id!(InvoiceId);
provider_id!(RefundId);
provider_id!(EventId);

/// Makes a retried mutating call safe: the same key never runs the operation twice.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdempotencyKey(String);

impl IdempotencyKey {
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// Deterministic key for one business action, such as paying order 42.
    pub fn from_operation(operation: &str, reference: Uuid) -> Self {
        Self(format!("{operation}:{reference}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

test_utils::tests_file!("_tests/test_ids.rs");
