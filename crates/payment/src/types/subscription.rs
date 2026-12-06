use chrono::{DateTime, Utc};
use url::Url;
use uuid::Uuid;

use super::Buyer;
use crate::ids::SubscriptionId;
use crate::money::Money;

/// A monthly subscription to start.
#[derive(Debug, Clone)]
pub struct SubscriptionRequest {
    /// The application's own order id. It comes back in notifications.
    pub reference: Uuid,
    /// What is taken every month.
    pub amount: Money,
    pub description: String,
    pub buyer: Buyer,
    pub return_url: Url,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SubscriptionState {
    /// Not paying yet, or paused.
    Pending,
    Active,
    PastDue,
    Canceled,
}

/// The current state of a subscription. Who may access what stays the application's rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionRecord {
    pub id: SubscriptionId,
    pub status: SubscriptionState,
    /// `None` once the provider plans no further charge.
    pub next_billing_at: Option<DateTime<Utc>>,
}
