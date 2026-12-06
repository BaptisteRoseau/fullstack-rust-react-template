use secrecy::ExposeSecret;
use stripe_shared::{CheckoutSession, CheckoutSessionMode};
use stripe_webhook::{EventObject, Webhook, WebhookError};

use super::client::Stripe;
use super::mapping::money_from_stripe;
use super::provider::to_record;
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId, SubscriptionId};
use crate::types::{Notification, ProviderEvent, RawNotification};

const SIGNATURE_HEADER: &str = "stripe-signature";

fn map_webhook_error(error: WebhookError) -> PaymentError {
    match error {
        WebhookError::BadSignature | WebhookError::BadHeader(_) => {
            PaymentError::InvalidSignature
        }
        WebhookError::BadTimestamp(_) => PaymentError::StaleWebhook,
        WebhookError::BadKey => PaymentError::Config("invalid webhook secret".to_owned()),
        WebhookError::BadParse(message) => PaymentError::Provider(message),
    }
}

fn subscription_started(session: &CheckoutSession) -> Option<ProviderEvent> {
    if session.mode != CheckoutSessionMode::Subscription {
        return None;
    }
    let subscription = session.subscription.as_ref()?;
    Some(ProviderEvent::SubscriptionStarted {
        subscription: SubscriptionId::new(subscription.id().as_str()),
        customer: session
            .customer
            .as_ref()
            .map(|customer| CustomerId::new(customer.id().as_str())),
        reference: session
            .client_reference_id
            .as_deref()
            .and_then(|reference| reference.parse().ok()),
    })
}

fn to_event(kind: &str, object: EventObject) -> Result<ProviderEvent, PaymentError> {
    let ignored = || ProviderEvent::Ignored {
        kind: kind.to_owned(),
    };
    Ok(match object {
        EventObject::PaymentIntentSucceeded(intent)
        | EventObject::PaymentIntentPaymentFailed(intent)
        | EventObject::PaymentIntentCanceled(intent) => {
            ProviderEvent::Payment(to_record(&intent)?)
        }
        EventObject::CheckoutSessionCompleted(session) => {
            subscription_started(&session).unwrap_or_else(ignored)
        }
        EventObject::CustomerSubscriptionDeleted(subscription) => {
            ProviderEvent::SubscriptionCanceled {
                subscription: SubscriptionId::new(subscription.id.as_str()),
            }
        }
        EventObject::RefundCreated(refund) => match &refund.payment_intent {
            Some(intent) => ProviderEvent::Refunded {
                payment: PaymentId::new(intent.id().as_str()),
                amount: money_from_stripe(refund.amount, &refund.currency)?,
            },
            None => ignored(),
        },
        _ => ignored(),
    })
}

impl Stripe {
    pub(super) async fn receive(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        let signature = notification
            .header(SIGNATURE_HEADER)
            .ok_or(PaymentError::InvalidSignature)?;
        let secret = self.webhook_secret.as_ref().ok_or_else(|| {
            PaymentError::Config("webhooks are not configured".to_owned())
        })?;
        let body = std::str::from_utf8(notification.body)
            .map_err(|_| PaymentError::InvalidSignature)?;
        let event = Webhook::construct_event(body, signature, secret.expose_secret())
            .map_err(map_webhook_error)?;
        let kind = event.type_.as_str().to_owned();
        let outcome = match to_event(&kind, event.data.object)? {
            ProviderEvent::Payment(record) => {
                ProviderEvent::Payment(self.linked_to_subscription(record).await?)
            }
            other => other,
        };
        Ok(Notification {
            id: EventId::new(event.id.as_str()),
            events: vec![outcome],
        })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
