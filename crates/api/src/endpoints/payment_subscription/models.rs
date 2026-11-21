use chrono::{DateTime, Utc};
use payment::types::{Subscription, SubscriptionStatus};
use serde::Serialize;
use utoipa::{ToResponse, ToSchema};

/// A subscription of the logged in user.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetSubscriptionResponse {
    pub id: String,
    /// The plan the user subscribed to.
    pub plan: String,
    /// `trialing`, `active`, `pastDue`, `paused`, `unpaid`, `canceled`, `incomplete` or `other`.
    pub status: String,
    pub current_period_end: DateTime<Utc>,
    /// Whether the subscription stops at the end of the current period.
    pub cancel_at_period_end: bool,
}

impl From<Subscription> for GetSubscriptionResponse {
    fn from(subscription: Subscription) -> Self {
        let status = match subscription.status {
            SubscriptionStatus::Trialing => "trialing",
            SubscriptionStatus::Active => "active",
            SubscriptionStatus::PastDue => "pastDue",
            SubscriptionStatus::Paused => "paused",
            SubscriptionStatus::Unpaid => "unpaid",
            SubscriptionStatus::Canceled => "canceled",
            SubscriptionStatus::Incomplete => "incomplete",
            _ => "other",
        };
        Self {
            id: subscription.id.to_string(),
            plan: subscription.plan.to_string(),
            status: status.to_owned(),
            current_period_end: subscription.current_period_end,
            cancel_at_period_end: subscription.cancel_at_period_end,
        }
    }
}
