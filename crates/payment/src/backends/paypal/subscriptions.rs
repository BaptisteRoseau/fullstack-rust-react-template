use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::PayPal;
use super::provider::{amount_json, pages};
use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::subscriptions::Subscriptions;
use crate::support::{chargeable_minor_units, segment};
use crate::types::{
    Checkout, SubscriptionRecord, SubscriptionRequest, SubscriptionState,
};

#[derive(Deserialize)]
struct Remote {
    status: String,
    billing_info: Option<BillingInfo>,
}

#[derive(Deserialize)]
struct BillingInfo {
    next_billing_time: Option<DateTime<Utc>>,
    #[serde(default)]
    failed_payments_count: u32,
}

fn to_record(
    id: SubscriptionId,
    remote: Remote,
) -> Result<SubscriptionRecord, PaymentError> {
    let failing = remote
        .billing_info
        .as_ref()
        .is_some_and(|billing| billing.failed_payments_count > 0);
    let status = match remote.status.as_str() {
        "APPROVAL_PENDING" | "APPROVED" => SubscriptionState::Pending,
        "ACTIVE" if failing => SubscriptionState::PastDue,
        "ACTIVE" => SubscriptionState::Active,
        "SUSPENDED" => SubscriptionState::PastDue,
        "CANCELLED" | "EXPIRED" => SubscriptionState::Canceled,
        other => {
            return Err(PaymentError::Provider(format!(
                "unknown subscription status `{other}`"
            )));
        }
    };
    Ok(SubscriptionRecord {
        id,
        next_billing_at: remote
            .billing_info
            .and_then(|billing| billing.next_billing_time)
            .filter(|_| status != SubscriptionState::Canceled),
        status,
    })
}

#[async_trait]
impl Subscriptions for PayPal {
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let plan = self.monthly_plan_id.as_deref().ok_or_else(|| {
            PaymentError::Config("no monthly plan is configured".to_owned())
        })?;
        let body = json!({
            "plan_id": plan,
            "custom_id": request.reference,
            "subscriber": {"email_address": request.buyer.email},
            "plan": {"billing_cycles": [{
                "sequence": 1,
                "pricing_scheme": {
                    "fixed_price": amount_json(minor_units, &request.amount),
                },
            }]},
            "application_context": pages(&request.return_url),
        });
        self.open(
            "v1/billing/subscriptions",
            body,
            request.reference,
            request.buyer.customer.clone(),
        )
        .await
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<SubscriptionRecord, PaymentError> {
        let path = format!("v1/billing/subscriptions/{}", segment(id.as_str())?);
        to_record(id.clone(), self.get(&path).await?)
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let path = format!("v1/billing/subscriptions/{}/cancel", segment(id.as_str())?);
        let _: Value = self
            .post_json(&path, None, json!({"reason": "Requested by the customer"}))
            .await?;
        Ok(())
    }
}

test_utils::tests_file!("_tests/test_subscriptions.rs");
