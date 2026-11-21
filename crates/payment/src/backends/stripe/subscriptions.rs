use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_billing::subscription::{
    CancelSubscription, CreateSubscription, CreateSubscriptionItems, ListSubscription,
    ListSubscriptionStatus, RetrieveSubscription, UpdateSubscription,
    UpdateSubscriptionItems, UpdateSubscriptionProrationBehavior,
};
use stripe_shared::SubscriptionStatus as StripeStatus;

use super::client::{Stripe, strategy};
use super::mapping::{map_error, metadata_to_stripe, timestamp};
use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, PlanId, SubscriptionId};
use crate::traits::Subscriptions;
use crate::types::{CancelAt, Subscription, SubscriptionRequest, SubscriptionStatus};

pub(super) fn subscription_status(
    status: &StripeStatus,
) -> Result<SubscriptionStatus, PaymentError> {
    match status {
        StripeStatus::Active => Ok(SubscriptionStatus::Active),
        StripeStatus::Trialing => Ok(SubscriptionStatus::Trialing),
        StripeStatus::PastDue => Ok(SubscriptionStatus::PastDue),
        StripeStatus::Paused => Ok(SubscriptionStatus::Paused),
        StripeStatus::Unpaid => Ok(SubscriptionStatus::Unpaid),
        StripeStatus::Incomplete => Ok(SubscriptionStatus::Incomplete),
        StripeStatus::Canceled | StripeStatus::IncompleteExpired => {
            Ok(SubscriptionStatus::Canceled)
        }
        StripeStatus::Unknown(other) => Err(PaymentError::Provider(format!(
            "unknown subscription status `{other}`"
        ))),
        _ => Err(PaymentError::Provider(
            "unsupported subscription status".to_owned(),
        )),
    }
}

fn to_subscription(
    subscription: stripe_shared::Subscription,
) -> Result<Subscription, PaymentError> {
    let item = subscription.items.data.first().ok_or_else(|| {
        PaymentError::Provider("the subscription has no item".to_owned())
    })?;
    Ok(Subscription {
        id: SubscriptionId::new(subscription.id.as_str()),
        customer: CustomerId::new(subscription.customer.id().as_str()),
        plan: PlanId::new(item.price.id.as_str()),
        status: subscription_status(&subscription.status)?,
        current_period_end: timestamp(item.current_period_end),
        cancel_at_period_end: subscription.cancel_at_period_end,
    })
}

impl Stripe {
    async fn first_item_id(&self, id: &SubscriptionId) -> Result<String, PaymentError> {
        let subscription = RetrieveSubscription::new(id.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        subscription
            .items
            .data
            .first()
            .map(|item| item.id.as_str().to_owned())
            .ok_or_else(|| {
                PaymentError::Provider("the subscription has no item".to_owned())
            })
    }
}

#[async_trait]
impl Subscriptions for Stripe {
    async fn create_subscription(
        &self,
        request: &SubscriptionRequest,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        if request.quantity == 0 {
            return Err(PaymentError::InvalidState(
                "quantity must be at least 1".to_owned(),
            ));
        }
        let mut item = CreateSubscriptionItems::new();
        item.price = Some(request.plan.as_str().to_owned());
        item.quantity = Some(u64::from(request.quantity));
        let mut builder = CreateSubscription::new()
            .customer(request.customer.as_str())
            .items(vec![item]);
        if let Some(metadata) = metadata_to_stripe(&request.metadata) {
            builder = builder.metadata(metadata);
        }
        if let Some(card) = &request.payment_method {
            builder = builder.default_payment_method(card.as_str());
        }
        if let Some(days) = request.trial_days {
            builder = builder.trial_period_days(days);
        }
        let created = builder
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_subscription(created)
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<Subscription, PaymentError> {
        let subscription = RetrieveSubscription::new(id.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_subscription(subscription)
    }

    async fn list_subscriptions(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<Subscription>, PaymentError> {
        let subscriptions = ListSubscription::new()
            .customer(customer.as_str())
            .status(ListSubscriptionStatus::All)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        subscriptions
            .data
            .into_iter()
            .map(to_subscription)
            .collect()
    }

    async fn change_plan(
        &self,
        id: &SubscriptionId,
        plan: &PlanId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        let mut item = UpdateSubscriptionItems::new();
        item.id = Some(self.first_item_id(id).await?);
        item.price = Some(plan.as_str().to_owned());
        let updated = UpdateSubscription::new(id.as_str())
            .items(vec![item])
            .proration_behavior(UpdateSubscriptionProrationBehavior::CreateProrations)
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_subscription(updated)
    }

    async fn cancel_subscription(
        &self,
        id: &SubscriptionId,
        when: CancelAt,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        let canceled = match when {
            CancelAt::Immediately => CancelSubscription::new(id.as_str())
                .customize()
                .request_strategy(strategy(key)?)
                .send(&self.client)
                .await
                .map_err(map_error)?,
            CancelAt::PeriodEnd => UpdateSubscription::new(id.as_str())
                .cancel_at_period_end(true)
                .customize()
                .request_strategy(strategy(key)?)
                .send(&self.client)
                .await
                .map_err(map_error)?,
        };
        to_subscription(canceled)
    }

    async fn resume_subscription(
        &self,
        id: &SubscriptionId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        let resumed = UpdateSubscription::new(id.as_str())
            .cancel_at_period_end(false)
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_subscription(resumed)
    }
}
