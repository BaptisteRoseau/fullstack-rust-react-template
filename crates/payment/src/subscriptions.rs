use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::types::{Checkout, SubscriptionRecord, SubscriptionRequest};

/// What a [`PaymentProvider`](crate::PaymentProvider) with recurring payments offers.
#[async_trait]
pub trait Subscriptions: Send + Sync {
    /// Prepares a page, hosted by the provider, where the buyer starts paying every month.
    ///
    /// The amount must come from the caller's own price data, never from a client request.
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError>;

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<SubscriptionRecord, PaymentError>;

    /// Stops the renewals. How long the buyer keeps access is the application's rule.
    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError>;
}
