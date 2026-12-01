use std::collections::BTreeMap;

use uuid::Uuid;

use super::PaymentRecord;
use crate::ids::{CustomerId, EventId, PaymentId, SubscriptionId};
use crate::money::Money;

/// A notification as received. The body must be the exact bytes.
#[derive(Debug, Clone, Copy)]
pub struct RawNotification<'a> {
    pub headers: &'a BTreeMap<String, String>,
    pub body: &'a [u8],
}

impl RawNotification<'_> {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ProviderEvent {
    Payment(PaymentRecord),
    /// The amount is what the notification reports: the part refunded, or the total so far.
    Refunded {
        payment: PaymentId,
        amount: Money,
    },
    SubscriptionStarted {
        subscription: SubscriptionId,
        customer: Option<CustomerId>,
        reference: Option<Uuid>,
    },
    SubscriptionCanceled {
        subscription: SubscriptionId,
    },
    Ignored {
        kind: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub id: EventId,
    pub events: Vec<ProviderEvent>,
}
