use chrono::{Months, Utc};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use url::form_urlencoded;
use uuid::Uuid;

use super::client::Mollie;
use super::provider::{JsonBody, RemotePayment, reference_of, to_record};
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId};
use crate::support::{composite_subscription, from_decimal, read_json, segment};
use crate::types::{Notification, ProviderEvent};

#[derive(Deserialize)]
struct Subscriptions {
    #[serde(rename = "_embedded")]
    embedded: Embedded,
}

#[derive(Deserialize)]
struct Embedded {
    subscriptions: Vec<Subscription>,
}

#[derive(Deserialize)]
struct Subscription {
    id: String,
    metadata: Option<Value>,
}

fn payment_id(body: &[u8]) -> Result<String, PaymentError> {
    form_urlencoded::parse(body)
        .find(|(key, value)| key == "id" && value.starts_with("tr_"))
        .and_then(|(_, value)| segment(&value).ok().map(str::to_owned))
        .ok_or(PaymentError::InvalidSignature)
}

/// The reference of the subscription this payment must start, if it is a first payment.
fn subscription_to_start(payment: &RemotePayment) -> Option<Uuid> {
    let monthly = payment.metadata.as_ref()?.get("billing")?.as_str()? == "monthly";
    let first = payment.sequence_type.as_deref() == Some("first");
    if monthly && first && payment.status == "paid" {
        return reference_of(payment.metadata.as_ref());
    }
    None
}

/// The first payment is made before the subscription exists, so it is linked afterwards.
fn link_first_payment(events: &mut [ProviderEvent], started: &ProviderEvent) {
    let ProviderEvent::SubscriptionStarted { subscription, .. } = started else {
        return;
    };
    for event in events {
        if let ProviderEvent::Payment(record) = event {
            record.subscription = Some(subscription.clone());
        }
    }
}

impl Mollie {
    /// A notification is unsigned and only names a payment, so the payment is read back.
    pub(super) async fn receive(
        &self,
        body: &[u8],
    ) -> Result<Notification, PaymentError> {
        let payment = self.read_payment(&payment_id(body)?).await?;
        let record = to_record(&payment)?;
        let refunded = payment
            .amount_refunded
            .as_ref()
            .map(|amount| from_decimal(&amount.value, &amount.currency))
            .transpose()?
            .filter(|amount| amount.is_positive());
        let id = EventId::new(format!(
            "{}_{}_{}",
            payment.id,
            payment.status,
            payment
                .amount_refunded
                .as_ref()
                .map_or("0", |amount| amount.value.as_str())
        ));
        let mut events = vec![ProviderEvent::Payment(record)];
        if let Some(amount) = refunded {
            events.push(ProviderEvent::Refunded {
                payment: PaymentId::new(payment.id.as_str()),
                amount,
            });
        }
        if let Some(reference) = subscription_to_start(&payment) {
            let started = self.ensure_subscription(&payment, reference).await?;
            link_first_payment(&mut events, &started);
            events.push(started);
        }
        Ok(Notification { id, events })
    }

    async fn ensure_subscription(
        &self,
        payment: &RemotePayment,
        reference: Uuid,
    ) -> Result<ProviderEvent, PaymentError> {
        let customer = payment.customer_id.as_deref().ok_or_else(|| {
            PaymentError::Provider("the payment has no customer".to_owned())
        })?;
        let path = format!("customers/{}/subscriptions", segment(customer)?);
        let existing: Subscriptions = read_json(self.request(Method::GET, &path)).await?;
        let found = existing
            .embedded
            .subscriptions
            .into_iter()
            .find(|candidate| {
                reference_of(candidate.metadata.as_ref()) == Some(reference)
            });
        let subscription = match found {
            Some(subscription) => subscription,
            None => {
                let start = payment
                    .paid_at
                    .unwrap_or_else(Utc::now)
                    .checked_add_months(Months::new(1))
                    .ok_or_else(|| {
                        PaymentError::Provider("invalid payment date".to_owned())
                    })?;
                let body = json!({
                    "amount": {
                        "value": payment.amount.value,
                        "currency": payment.amount.currency,
                    },
                    "interval": "1 month",
                    "startDate": start.date_naive(),
                    "description": format!("Subscription {reference}"),
                    "webhookUrl": self.notification_url,
                    "metadata": {"reference": reference},
                });
                read_json(
                    self.request(Method::POST, &path)
                        .header("Idempotency-Key", format!("subscription-{reference}"))
                        .json_body(&body),
                )
                .await?
            }
        };
        Ok(ProviderEvent::SubscriptionStarted {
            subscription: composite_subscription(customer, &subscription.id),
            customer: Some(CustomerId::new(customer)),
            reference: Some(reference),
        })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
