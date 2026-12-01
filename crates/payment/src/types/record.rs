use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::{CustomerId, PaymentId, SubscriptionId};
use crate::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaymentState {
    Pending,
    Succeeded,
    Failed,
    Canceled,
    Refunded,
}

/// What the application stores about a payment. It holds no card data.
#[derive(Debug, Clone, PartialEq)]
pub struct PaymentRecord {
    pub id: PaymentId,
    pub reference: Option<Uuid>,
    pub customer: Option<CustomerId>,
    pub subscription: Option<SubscriptionId>,
    pub amount: Money,
    pub status: PaymentState,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaymentPage {
    pub payments: Vec<PaymentRecord>,
    /// Goes back in `Page::starting_after` to read the following page.
    pub next: Option<String>,
}
