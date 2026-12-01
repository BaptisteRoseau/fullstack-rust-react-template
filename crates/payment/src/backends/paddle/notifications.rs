use chrono::Utc;
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::Value;

use super::client::Paddle;
use super::provider::{Totals, Transaction, amount_of, reference_of, to_record};
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId, SubscriptionId};
use crate::support::verify_hex_hmac;
use crate::types::{Notification, ProviderEvent, RawNotification};

const SIGNATURE_HEADER: &str = "paddle-signature";
const TOLERANCE_SECONDS: i64 = 300;

#[derive(Deserialize)]
struct Event {
    event_id: String,
    event_type: String,
    data: Value,
}

#[derive(Deserialize)]
struct Subscription {
    id: String,
    customer_id: Option<String>,
    custom_data: Option<Value>,
}

#[derive(Deserialize)]
struct Adjustment {
    action: String,
    status: String,
    transaction_id: String,
    currency_code: String,
    totals: Totals,
}

fn read<T: serde::de::DeserializeOwned>(data: Value) -> Result<T, PaymentError> {
    serde_json::from_value(data)
        .map_err(|_| PaymentError::Provider("unexpected notification".to_owned()))
}

fn to_event(kind: &str, data: Value) -> Result<ProviderEvent, PaymentError> {
    let ignored = || ProviderEvent::Ignored {
        kind: kind.to_owned(),
    };
    Ok(match kind {
        "transaction.completed" | "transaction.payment_failed" => {
            let transaction: Transaction = read(data)?;
            ProviderEvent::Payment(to_record(&transaction)?)
        }
        "subscription.created" => {
            let subscription: Subscription = read(data)?;
            ProviderEvent::SubscriptionStarted {
                subscription: SubscriptionId::new(subscription.id),
                customer: subscription.customer_id.map(CustomerId::new),
                reference: reference_of(subscription.custom_data.as_ref()),
            }
        }
        "subscription.canceled" => {
            let subscription: Subscription = read(data)?;
            ProviderEvent::SubscriptionCanceled {
                subscription: SubscriptionId::new(subscription.id),
            }
        }
        "adjustment.created" | "adjustment.updated" => {
            let adjustment: Adjustment = read(data)?;
            if adjustment.action != "refund" || adjustment.status != "approved" {
                return Ok(ignored());
            }
            ProviderEvent::Refunded {
                amount: amount_of(&adjustment.totals.total, &adjustment.currency_code)?,
                payment: PaymentId::new(adjustment.transaction_id),
            }
        }
        _ => ignored(),
    })
}

/// Splits `ts=<seconds>;h1=<hex>`.
fn split_header(header: &str) -> Option<(i64, &str)> {
    let field = |name: &str| {
        header
            .split(';')
            .filter_map(|part| part.split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    };
    Some((field("ts")?.parse().ok()?, field("h1")?))
}

impl Paddle {
    pub(super) fn receive(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        let secret = self.webhook_secret.as_ref().ok_or_else(|| {
            PaymentError::Config("notifications are not configured".to_owned())
        })?;
        let (timestamp, signature) = notification
            .header(SIGNATURE_HEADER)
            .and_then(split_header)
            .ok_or(PaymentError::InvalidSignature)?;
        let mut message = format!("{timestamp}:").into_bytes();
        message.extend_from_slice(notification.body);
        verify_hex_hmac(secret.expose_secret().as_bytes(), &message, signature)?;
        if Utc::now().timestamp().abs_diff(timestamp) > TOLERANCE_SECONDS.unsigned_abs() {
            return Err(PaymentError::StaleWebhook);
        }
        let event: Event = serde_json::from_slice(notification.body)
            .map_err(|_| PaymentError::Provider("unexpected notification".to_owned()))?;
        Ok(Notification {
            id: EventId::new(event.event_id),
            events: vec![to_event(&event.event_type, event.data)?],
        })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
