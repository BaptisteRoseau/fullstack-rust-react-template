use chrono::{DateTime, Utc};
use url::Url;

use super::{ClientSecret, Metadata};
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, RefundId};
use crate::money::Money;

#[derive(Debug, Clone)]
pub struct PaymentRequest {
    pub customer: CustomerId,
    pub amount: Money,
    pub payment_method: Option<PaymentMethodId>,
    pub description: Option<String>,
    pub return_url: Option<Url>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone)]
pub struct Payment {
    pub id: PaymentId,
    pub amount: Money,
    pub status: PaymentStatus,
    pub client_secret: Option<ClientSecret>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaymentStatus {
    RequiresPaymentMethod,
    RequiresAction,
    Processing,
    Succeeded,
    Canceled,
    Failed,
}

#[derive(Debug, Clone)]
pub struct Refund {
    pub id: RefundId,
    pub payment: PaymentId,
    pub amount: Money,
    pub status: RefundStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefundStatus {
    Pending,
    Succeeded,
    Failed,
    Canceled,
}
