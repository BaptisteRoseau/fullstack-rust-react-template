use async_trait::async_trait;
use uuid::Uuid;

use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::types::{
    Checkout, CheckoutRequest, Notification, Page, PaymentPage, PaymentRecord,
    RawNotification, SavedCard,
};

/// The smallest interface a hosted-checkout payment provider can offer.
///
/// An operation the provider cannot do answers [`PaymentError::Unsupported`].
#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn name(&self) -> &'static str;

    /// Prepares a page, hosted by the provider, where the buyer pays.
    ///
    /// The amount must come from the caller's own price data, never from a client request.
    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError>;

    /// Verifies a notification and finishes what the provider leaves to the merchant, such as
    /// capturing an approved order or starting a subscription.
    ///
    /// A provider sends a notification again until it is accepted, so the caller must claim the
    /// raw body once before calling this.
    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError>;

    async fn get_payment(&self, id: &PaymentId) -> Result<PaymentRecord, PaymentError>;

    /// A `None` amount refunds everything. A retry with the same `reference` refunds once, on
    /// the providers that have idempotency keys.
    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        reference: Uuid,
    ) -> Result<(), PaymentError>;

    /// Stops the renewals. How long the buyer keeps access is the application's rule.
    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError>;

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError>;

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError>;

    /// The past payments of a customer, as far as the provider keeps them.
    async fn list_payments(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<PaymentPage, PaymentError>;
}
