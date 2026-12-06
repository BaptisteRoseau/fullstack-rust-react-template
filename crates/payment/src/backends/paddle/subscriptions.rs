use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::Paddle;
use super::provider::Sale;
use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::subscriptions::Subscriptions;
use crate::support::segment;
use crate::types::{
    Checkout, SubscriptionRecord, SubscriptionRequest, SubscriptionState,
};

#[derive(Deserialize)]
struct Remote {
    status: String,
    next_billed_at: Option<DateTime<Utc>>,
    scheduled_change: Option<ScheduledChange>,
}

#[derive(Deserialize)]
struct ScheduledChange {
    action: String,
}

fn to_record(
    id: SubscriptionId,
    remote: Remote,
) -> Result<SubscriptionRecord, PaymentError> {
    let status = match remote.status.as_str() {
        "active" | "trialing" => SubscriptionState::Active,
        "past_due" => SubscriptionState::PastDue,
        "paused" => SubscriptionState::Pending,
        "canceled" => SubscriptionState::Canceled,
        other => {
            return Err(PaymentError::Provider(format!(
                "unknown subscription status `{other}`"
            )));
        }
    };
    let stopping = remote
        .scheduled_change
        .is_some_and(|change| change.action == "cancel");
    Ok(SubscriptionRecord {
        id,
        next_billing_at: remote
            .next_billed_at
            .filter(|_| !stopping && status != SubscriptionState::Canceled),
        status,
    })
}

#[async_trait]
impl Subscriptions for Paddle {
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError> {
        self.open(Sale {
            amount: &request.amount,
            description: &request.description,
            reference: request.reference,
            customer: request.buyer.customer.as_ref(),
            billing_cycle: json!({"interval": "month", "frequency": 1}),
        })
        .await
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<SubscriptionRecord, PaymentError> {
        let path = format!("subscriptions/{}", segment(id.as_str())?);
        to_record(id.clone(), self.get(&path).await?)
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let path = format!("subscriptions/{}/cancel", segment(id.as_str())?);
        let _: Value = self
            .post(&path, json!({"effective_from": "next_billing_period"}))
            .await?;
        Ok(())
    }
}

test_utils::tests_file!("_tests/test_subscriptions.rs");
