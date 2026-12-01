use serde::Deserialize;
use serde_json::{Value, json};

use super::client::PayPal;
use super::provider::{Amount, Capture, Link, to_record};
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId, SubscriptionId};
use crate::support::{from_decimal, segment};
use crate::types::{
    Notification, PaymentRecord, PaymentState, ProviderEvent, RawNotification,
};

#[derive(Deserialize)]
struct Event {
    id: String,
    event_type: String,
    resource: Value,
}

#[derive(Deserialize)]
struct Verification {
    verification_status: String,
}

#[derive(Deserialize)]
struct Order {
    id: String,
    purchase_units: Vec<Unit>,
}

#[derive(Deserialize)]
struct Unit {
    payments: Option<UnitPayments>,
}

#[derive(Deserialize)]
struct UnitPayments {
    #[serde(default)]
    captures: Vec<Capture>,
}

#[derive(Deserialize)]
struct Resource {
    id: String,
}

#[derive(Deserialize)]
struct Refund {
    amount: Amount,
    #[serde(default)]
    links: Vec<Link>,
}

#[derive(Deserialize)]
struct Subscription {
    id: String,
    custom_id: Option<String>,
    subscriber: Option<Subscriber>,
}

#[derive(Deserialize)]
struct Subscriber {
    payer_id: Option<String>,
}

/// A payment of a subscription, which PayPal still reports in its older shape.
#[derive(Deserialize)]
struct Sale {
    id: String,
    amount: SaleAmount,
    billing_agreement_id: Option<String>,
    custom: Option<String>,
}

#[derive(Deserialize)]
struct SaleAmount {
    total: String,
    currency: String,
}

fn read<T: serde::de::DeserializeOwned>(resource: Value) -> Result<T, PaymentError> {
    serde_json::from_value(resource)
        .map_err(|_| PaymentError::Provider("unexpected notification".to_owned()))
}

/// The events that need no further call to PayPal.
fn to_event(kind: &str, resource: Value) -> Result<ProviderEvent, PaymentError> {
    Ok(match kind {
        "PAYMENT.CAPTURE.COMPLETED"
        | "PAYMENT.CAPTURE.DENIED"
        | "PAYMENT.CAPTURE.PENDING" => {
            ProviderEvent::Payment(to_record(read(resource)?)?)
        }
        "PAYMENT.CAPTURE.REFUNDED" => {
            let refund: Refund = read(resource)?;
            let capture = refund
                .links
                .iter()
                .find(|link| link.rel == "up")
                .and_then(|link| link.href.path_segments()?.next_back())
                .ok_or_else(|| {
                    PaymentError::Provider("the refund names no payment".to_owned())
                })?;
            ProviderEvent::Refunded {
                payment: PaymentId::new(capture),
                amount: from_decimal(&refund.amount.value, &refund.amount.currency_code)?,
            }
        }
        "BILLING.SUBSCRIPTION.ACTIVATED" => {
            let subscription: Subscription = read(resource)?;
            ProviderEvent::SubscriptionStarted {
                subscription: SubscriptionId::new(subscription.id),
                customer: subscription
                    .subscriber
                    .and_then(|subscriber| subscriber.payer_id)
                    .map(CustomerId::new),
                reference: subscription.custom_id.and_then(|id| id.parse().ok()),
            }
        }
        "BILLING.SUBSCRIPTION.CANCELLED" | "BILLING.SUBSCRIPTION.EXPIRED" => {
            let subscription: Subscription = read(resource)?;
            ProviderEvent::SubscriptionCanceled {
                subscription: SubscriptionId::new(subscription.id),
            }
        }
        "PAYMENT.SALE.COMPLETED" => {
            let sale: Sale = read(resource)?;
            ProviderEvent::Payment(PaymentRecord {
                amount: from_decimal(&sale.amount.total, &sale.amount.currency)?,
                id: PaymentId::new(sale.id),
                reference: sale.custom.and_then(|id| id.parse().ok()),
                customer: None,
                subscription: sale.billing_agreement_id.map(SubscriptionId::new),
                status: PaymentState::Succeeded,
                created_at: None,
            })
        }
        _ => ProviderEvent::Ignored {
            kind: kind.to_owned(),
        },
    })
}

impl PayPal {
    /// Asks PayPal whether it sent this body. The body is passed on byte for byte.
    async fn verify(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<(), PaymentError> {
        let webhook_id = self.webhook_id.as_deref().ok_or_else(|| {
            PaymentError::Config("notifications are not configured".to_owned())
        })?;
        let header = |name: &str| {
            notification
                .header(name)
                .ok_or(PaymentError::InvalidSignature)
        };
        let fields = json!({
            "auth_algo": header("paypal-auth-algo")?,
            "cert_url": header("paypal-cert-url")?,
            "transmission_id": header("paypal-transmission-id")?,
            "transmission_sig": header("paypal-transmission-sig")?,
            "transmission_time": header("paypal-transmission-time")?,
            "webhook_id": webhook_id,
        })
        .to_string();
        let event: Box<str> = std::str::from_utf8(notification.body)
            .ok()
            .filter(|body| serde_json::from_str::<Event>(body).is_ok())
            .ok_or(PaymentError::InvalidSignature)?
            .into();
        let open = fields.trim_end_matches('}');
        let body = format!("{open},\"webhook_event\":{event}}}");
        let verification: Verification = self
            .post("v1/notifications/verify-webhook-signature", None, body)
            .await?;
        if verification.verification_status == "SUCCESS" {
            return Ok(());
        }
        Err(PaymentError::InvalidSignature)
    }

    async fn capture(&self, order: &str) -> Result<ProviderEvent, PaymentError> {
        let path = format!("v2/checkout/orders/{}/capture", segment(order)?);
        let captured: Order = self
            .post_json(&path, Some(format!("capture-{order}")), json!({}))
            .await?;
        let capture = captured
            .purchase_units
            .into_iter()
            .filter_map(|unit| unit.payments)
            .find_map(|payments| payments.captures.into_iter().next())
            .ok_or_else(|| {
                PaymentError::Provider(format!("order {} was not paid", captured.id))
            })?;
        Ok(ProviderEvent::Payment(to_record(capture)?))
    }

    pub(super) async fn receive(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.verify(notification).await?;
        let event: Event = serde_json::from_slice(notification.body)
            .map_err(|_| PaymentError::Provider("unexpected notification".to_owned()))?;
        let outcome = if event.event_type == "CHECKOUT.ORDER.APPROVED" {
            let order: Resource = read(event.resource)?;
            self.capture(&order.id).await?
        } else {
            to_event(&event.event_type, event.resource)?
        };
        Ok(Notification {
            id: EventId::new(event.id),
            events: vec![outcome],
        })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
