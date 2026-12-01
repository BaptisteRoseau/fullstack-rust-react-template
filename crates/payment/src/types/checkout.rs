use url::Url;
use uuid::Uuid;

use crate::ids::{CustomerId, PaymentId};
use crate::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Billing {
    Once,
    Monthly,
}

#[derive(Debug, Clone)]
pub struct Buyer {
    /// The application's own user id.
    pub reference: Uuid,
    pub email: String,
    /// What an earlier checkout or notification answered, so the provider reuses it.
    pub customer: Option<CustomerId>,
}

#[derive(Debug, Clone)]
pub struct CheckoutRequest {
    /// The application's own order id. It comes back in notifications.
    pub reference: Uuid,
    pub amount: Money,
    pub billing: Billing,
    pub description: String,
    pub buyer: Buyer,
    pub return_url: Url,
}

#[derive(Debug, Clone)]
pub struct Checkout {
    /// Where to send the buyer.
    pub url: Url,
    /// Present when the payment id is known before the buyer pays.
    pub payment: Option<PaymentId>,
    pub customer: Option<CustomerId>,
}
