use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::{IdempotencyKey, PaymentId};
use crate::money::Money;
use crate::types::{Payment, PaymentRequest, Refund};

#[async_trait]
pub trait Payments: Send + Sync {
    /// The amount must come from the caller's own price data, never from a client request.
    async fn create_payment(
        &self,
        request: &PaymentRequest,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError>;

    async fn get_payment(&self, id: &PaymentId) -> Result<Payment, PaymentError>;

    async fn cancel_payment(
        &self,
        id: &PaymentId,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError>;

    /// A `None` amount refunds everything still refundable.
    async fn refund_payment(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        key: &IdempotencyKey,
    ) -> Result<Refund, PaymentError>;
}
