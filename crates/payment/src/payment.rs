use crate::traits::{
    Customers, Invoices, PaymentMethods, Payments, Subscriptions, Webhooks,
};

/// Everything a payment provider offers. `app_core` holds an `Arc<dyn PaymentGateway>`.
pub trait PaymentGateway:
    Customers + Payments + PaymentMethods + Subscriptions + Invoices + Webhooks
{
}

impl<T> PaymentGateway for T where
    T: Customers + Payments + PaymentMethods + Subscriptions + Invoices + Webhooks
{
}
