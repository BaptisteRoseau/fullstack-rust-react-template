use async_trait::async_trait;
use chrono::{DateTime, Datelike, Months, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::SystemPay;
use super::provider::Order;
use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::subscriptions::Subscriptions;
use crate::support::split_subscription;
use crate::types::{
    Checkout, SubscriptionRecord, SubscriptionRequest, SubscriptionState,
};

const LAST_DAY_OF_EVERY_MONTH: u32 = 28;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Remote {
    effect_date: DateTime<Utc>,
    cancel_date: Option<DateTime<Utc>>,
}

pub(super) fn wire_date(date: DateTime<Utc>) -> String {
    date.format("%Y-%m-%dT%H:%M:%S+00:00").to_string()
}

pub(super) fn monthly_rule(start: DateTime<Utc>) -> String {
    if start.day() > LAST_DAY_OF_EVERY_MONTH {
        return "RRULE:FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1".to_owned();
    }
    format!("RRULE:FREQ=MONTHLY;BYMONTHDAY={}", start.day())
}

/// The first monthly date after `now`, counted from the first renewal.
fn next_renewal(start: DateTime<Utc>, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    (0..)
        .map_while(|months| start.checked_add_months(Months::new(months)))
        .find(|date| *date > now)
}

/// SystemPay reports no status, so a failing renewal still reads as active.
fn to_record(
    id: SubscriptionId,
    remote: Remote,
    now: DateTime<Utc>,
) -> SubscriptionRecord {
    let canceled = remote.cancel_date.is_some_and(|date| date <= now);
    let next_billing_at = match remote.cancel_date {
        Some(_) => None,
        None => next_renewal(remote.effect_date, now),
    };
    SubscriptionRecord {
        id,
        status: if canceled {
            SubscriptionState::Canceled
        } else {
            SubscriptionState::Active
        },
        next_billing_at,
    }
}

fn identity(id: &SubscriptionId) -> Result<Value, PaymentError> {
    let (card, subscription) = split_subscription(id)?;
    Ok(json!({"subscriptionId": subscription, "paymentMethodToken": card}))
}

#[async_trait]
impl Subscriptions for SystemPay {
    /// Takes the first month now. The notification of that payment starts the renewals.
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError> {
        self.open(Order {
            amount: &request.amount,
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
        let remote = self.call("Subscription/Get", identity(id)?).await?;
        Ok(to_record(id.clone(), remote, Utc::now()))
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let _: Value = self.call("Subscription/Cancel", identity(id)?).await?;
        Ok(())
    }
}

test_utils::tests_file!("_tests/test_subscriptions.rs");
