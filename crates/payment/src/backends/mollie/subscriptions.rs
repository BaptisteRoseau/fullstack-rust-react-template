use async_trait::async_trait;
use chrono::{NaiveDate, NaiveTime};
use reqwest::Method;
use serde::Deserialize;
use serde_json::Value;

use super::client::Mollie;
use super::provider::FirstPayment;
use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::subscriptions::Subscriptions;
use crate::support::{read_json, split_subscription};
use crate::types::{
    Checkout, SubscriptionRecord, SubscriptionRequest, SubscriptionState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Remote {
    status: String,
    next_payment_date: Option<NaiveDate>,
}

fn to_record(
    id: SubscriptionId,
    remote: Remote,
) -> Result<SubscriptionRecord, PaymentError> {
    let status = match remote.status.as_str() {
        "pending" => SubscriptionState::Pending,
        "active" => SubscriptionState::Active,
        "suspended" => SubscriptionState::PastDue,
        "canceled" | "completed" => SubscriptionState::Canceled,
        other => {
            return Err(PaymentError::Provider(format!(
                "unknown subscription status `{other}`"
            )));
        }
    };
    Ok(SubscriptionRecord {
        id,
        next_billing_at: remote
            .next_payment_date
            .filter(|_| status != SubscriptionState::Canceled)
            .map(|date| date.and_time(NaiveTime::MIN).and_utc()),
        status,
    })
}

fn path_of(id: &SubscriptionId) -> Result<String, PaymentError> {
    let (customer, subscription) = split_subscription(id)?;
    Ok(format!("customers/{customer}/subscriptions/{subscription}"))
}

#[async_trait]
impl Subscriptions for Mollie {
    /// Takes the first month now. The notification of that payment starts the renewals.
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError> {
        self.open(FirstPayment {
            amount: &request.amount,
            description: &request.description,
            reference: request.reference,
            buyer: &request.buyer,
            return_url: &request.return_url,
            recurring: true,
        })
        .await
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<SubscriptionRecord, PaymentError> {
        let remote = read_json(self.request(Method::GET, &path_of(id)?)).await?;
        to_record(id.clone(), remote)
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let _: Value = read_json(self.request(Method::DELETE, &path_of(id)?)).await?;
        Ok(())
    }
}

test_utils::tests_file!("_tests/test_subscriptions.rs");
