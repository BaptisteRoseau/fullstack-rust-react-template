use super::SubscriptionStatus;
use crate::ids::{
    CustomerId, EventId, InvoiceId, PaymentId, PaymentMethodId, RefundId, SubscriptionId,
};

/// A verified webhook. Carries ids only: read the current state through the traits.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaymentEvent {
    PaymentSucceeded {
        id: EventId,
        payment: PaymentId,
    },
    PaymentFailed {
        id: EventId,
        payment: PaymentId,
    },
    PaymentRefunded {
        id: EventId,
        payment: PaymentId,
        refund: RefundId,
    },
    SubscriptionUpdated {
        id: EventId,
        subscription: SubscriptionId,
        status: SubscriptionStatus,
    },
    SubscriptionCanceled {
        id: EventId,
        subscription: SubscriptionId,
    },
    InvoiceFinalized {
        id: EventId,
        invoice: InvoiceId,
    },
    InvoicePaid {
        id: EventId,
        invoice: InvoiceId,
    },
    InvoicePaymentFailed {
        id: EventId,
        invoice: InvoiceId,
    },
    CardUpdated {
        id: EventId,
        customer: CustomerId,
        card: PaymentMethodId,
    },
    Ignored {
        id: EventId,
        kind: String,
    },
}
