use chrono::{DateTime, Utc};

use super::Metadata;
use crate::ids::{CustomerId, PaymentMethodId, PlanId, SubscriptionId};

#[derive(Debug, Clone)]
pub struct SubscriptionRequest {
    pub customer: CustomerId,
    pub plan: PlanId,
    pub quantity: u32,
    pub payment_method: Option<PaymentMethodId>,
    pub trial_days: Option<u32>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone)]
pub struct Subscription {
    pub id: SubscriptionId,
    pub customer: CustomerId,
    pub plan: PlanId,
    pub status: SubscriptionStatus,
    pub current_period_end: DateTime<Utc>,
    pub cancel_at_period_end: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SubscriptionStatus {
    Trialing,
    Active,
    PastDue,
    Paused,
    Unpaid,
    Canceled,
    Incomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelAt {
    Immediately,
    PeriodEnd,
}
