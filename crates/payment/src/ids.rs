use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
