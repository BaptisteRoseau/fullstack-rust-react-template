use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, PlanId, SubscriptionId};
use crate::types::{CancelAt, Subscription, SubscriptionRequest};

#[async_trait]
pub trait Subscriptions: Send + Sync {
    async fn create_subscription(
        &self,
        request: &SubscriptionRequest,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError>;

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<Subscription, PaymentError>;

    async fn list_subscriptions(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<Subscription>, PaymentError>;

    async fn change_plan(
        &self,
        id: &SubscriptionId,
        plan: &PlanId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError>;

    async fn cancel_subscription(
        &self,
        id: &SubscriptionId,
        when: CancelAt,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError>;

    async fn resume_subscription(
        &self,
        id: &SubscriptionId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError>;
}
