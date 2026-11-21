use secrecy::ExposeSecret;
use stripe_webhook::{EventObject, Webhook, WebhookError};

use super::client::Stripe;
use super::subscriptions::subscription_status;
use crate::error::PaymentError;
use crate::ids::{
    CustomerId, EventId, InvoiceId, PaymentId, PaymentMethodId, RefundId, SubscriptionId,
};
use crate::traits::Webhooks;
use crate::types::PaymentEvent;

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

fn invoice_id(invoice: &stripe_shared::Invoice) -> Option<InvoiceId> {
    invoice.id.as_ref().map(|id| InvoiceId::new(id.as_str()))
}

fn to_payment_event(
    id: EventId,
    kind: &str,
    object: EventObject,
) -> Result<PaymentEvent, PaymentError> {
    let ignored = |id: EventId| PaymentEvent::Ignored {
        id,
        kind: kind.to_owned(),
    };
    let event = match object {
        EventObject::PaymentIntentSucceeded(intent) => PaymentEvent::PaymentSucceeded {
            id,
            payment: PaymentId::new(intent.id.as_str()),
        },
        EventObject::PaymentIntentPaymentFailed(intent) => PaymentEvent::PaymentFailed {
            id,
            payment: PaymentId::new(intent.id.as_str()),
        },
        EventObject::RefundCreated(refund) => match &refund.payment_intent {
            Some(intent) => PaymentEvent::PaymentRefunded {
                id,
                payment: PaymentId::new(intent.id().as_str()),
                refund: RefundId::new(refund.id.as_str()),
            },
            None => ignored(id),
        },
        EventObject::CustomerSubscriptionUpdated(subscription) => {
            PaymentEvent::SubscriptionUpdated {
                id,
                status: subscription_status(&subscription.status)?,
                subscription: SubscriptionId::new(subscription.id.as_str()),
            }
        }
        EventObject::CustomerSubscriptionDeleted(subscription) => {
            PaymentEvent::SubscriptionCanceled {
                id,
                subscription: SubscriptionId::new(subscription.id.as_str()),
            }
        }
        EventObject::InvoiceFinalized(invoice) => match invoice_id(&invoice) {
            Some(invoice) => PaymentEvent::InvoiceFinalized { id, invoice },
            None => ignored(id),
        },
        EventObject::InvoicePaid(invoice) => match invoice_id(&invoice) {
            Some(invoice) => PaymentEvent::InvoicePaid { id, invoice },
            None => ignored(id),
        },
        EventObject::InvoicePaymentFailed(invoice) => match invoice_id(&invoice) {
            Some(invoice) => PaymentEvent::InvoicePaymentFailed { id, invoice },
            None => ignored(id),
        },
        EventObject::PaymentMethodUpdated(method)
        | EventObject::PaymentMethodAutomaticallyUpdated(method) => {
            match &method.customer {
                Some(customer) => PaymentEvent::CardUpdated {
                    id,
                    customer: CustomerId::new(customer.id().as_str()),
                    card: PaymentMethodId::new(method.id.as_str()),
                },
                None => ignored(id),
            }
        }
        _ => ignored(id),
    };
    Ok(event)
}

impl Webhooks for Stripe {
    fn parse_event(
        &self,
        payload: &[u8],
        signature_header: &str,
    ) -> Result<PaymentEvent, PaymentError> {
        let secret = self.webhook_secret.as_ref().ok_or_else(|| {
            PaymentError::Config("webhooks are not configured".to_owned())
        })?;
        let body =
            std::str::from_utf8(payload).map_err(|_| PaymentError::InvalidSignature)?;
        let event =
            Webhook::construct_event(body, signature_header, secret.expose_secret())
                .map_err(map_webhook_error)?;
        to_payment_event(
            EventId::new(event.id.as_str()),
            event.type_.as_str(),
            event.data.object,
        )
    }
}

test_utils::tests_file!("_tests/test_webhooks.rs");
