use std::collections::HashMap;

use chrono::Months;
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::json;
use url::form_urlencoded;
use uuid::Uuid;

use super::client::SystemPay;
use super::provider::{Transaction, reference_of, to_record};
use super::subscriptions::{monthly_rule, wire_date};
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId};
use crate::support::{composite_subscription, money, verify_hex_hmac};
use crate::types::{Notification, ProviderEvent};

const ALGORITHM: &str = "sha256_hmac";
const SERVER_KEY: &str = "password";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    order_status: String,
    order_details: OrderDetails,
    customer: Option<Customer>,
    #[serde(default)]
    transactions: Vec<Transaction>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrderDetails {
    order_id: String,
}

#[derive(Deserialize)]
struct Customer {
    reference: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Created {
    subscription_id: String,
}

/// The monthly subscription a paid first payment must start.
struct Pending<'a> {
    reference: Uuid,
    card: &'a str,
    transaction: &'a Transaction,
}

fn subscription_to_start(answer: &Answer) -> Option<Pending<'_>> {
    let transaction = answer.transactions.first()?;
    let metadata = transaction.metadata.as_ref();
    let monthly = metadata?.get("billing")?.as_str()? == "monthly";
    if !monthly || answer.order_status != "PAID" {
        return None;
    }
    Some(Pending {
        reference: reference_of(metadata)?,
        card: transaction.payment_method_token.as_deref()?,
        transaction,
    })
}

fn to_event(answer: &Answer) -> Result<ProviderEvent, PaymentError> {
    let payment = PaymentId::new(answer.order_details.order_id.as_str());
    let customer = answer
        .customer
        .as_ref()
        .and_then(|customer| customer.reference.as_deref())
        .map(CustomerId::new);
    let Some(transaction) = answer.transactions.first() else {
        return Ok(ProviderEvent::Ignored {
            kind: answer.order_status.clone(),
        });
    };
    if transaction.operation_type.as_deref() == Some("CREDIT") {
        return Ok(ProviderEvent::Refunded {
            payment,
            amount: money(transaction.amount, &transaction.currency)?,
        });
    }
    Ok(ProviderEvent::Payment(to_record(
        payment,
        customer,
        transaction,
    )?))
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

/// Reads the signed answer of an IPN form body.
fn verified_answer(
    password: &[u8],
    payload: &[u8],
) -> Result<(String, Answer), PaymentError> {
    let fields: HashMap<_, _> = form_urlencoded::parse(payload).collect();
    let field = |name: &str| {
        fields
            .get(name)
            .map(AsRef::as_ref)
            .ok_or(PaymentError::InvalidSignature)
    };
    if field("kr-hash-algorithm")? != ALGORITHM || field("kr-hash-key")? != SERVER_KEY {
        return Err(PaymentError::InvalidSignature);
    }
    let signature = field("kr-hash")?;
    let answer = field("kr-answer")?.replace("\\/", "/");
    verify_hex_hmac(password, answer.as_bytes(), signature)?;
    let answer = serde_json::from_str(&answer)
        .map_err(|_| PaymentError::Provider("unexpected notification".to_owned()))?;
    Ok((signature.to_owned(), answer))
}

impl SystemPay {
    pub(super) async fn receive(
        &self,
        payload: &[u8],
    ) -> Result<Notification, PaymentError> {
        let (signature, answer) =
            verified_answer(self.password.expose_secret().as_bytes(), payload)?;
        let mut events = vec![to_event(&answer)?];
        if let Some(pending) = subscription_to_start(&answer) {
            let started = self.register_renewals(pending).await?;
            link_first_payment(&mut events, &started);
            events.push(started);
        }
        Ok(Notification {
            id: EventId::new(signature),
            events,
        })
    }

    /// SystemPay cannot say whether this was done before, so a repeated notification would
    /// start a second subscription.
    async fn register_renewals(
        &self,
        pending: Pending<'_>,
    ) -> Result<ProviderEvent, PaymentError> {
        let start = pending
            .transaction
            .creation_date
            .checked_add_months(Months::new(1))
            .ok_or_else(|| PaymentError::Provider("invalid payment date".to_owned()))?;
        let created: Created = self
            .call(
                "Charge/CreateSubscription",
                json!({
                    "amount": pending.transaction.amount,
                    "currency": pending.transaction.currency,
                    "effectDate": wire_date(start),
                    "rrule": monthly_rule(start),
                    "paymentMethodToken": pending.card,
                    "orderId": pending.reference,
                    "metadata": {"reference": pending.reference},
                }),
            )
            .await?;
        Ok(ProviderEvent::SubscriptionStarted {
            subscription: composite_subscription(pending.card, &created.subscription_id),
            customer: None,
            reference: Some(pending.reference),
        })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
