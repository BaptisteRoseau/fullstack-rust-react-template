use async_trait::async_trait;
use stripe_billing::subscription::{RetrieveSubscription, UpdateSubscription};
use stripe_checkout::checkout_session::{
    CreateCheckoutSessionLineItemsPriceDataRecurring,
    CreateCheckoutSessionLineItemsPriceDataRecurringInterval,
    CreateCheckoutSessionSubscriptionData,
};
use stripe_shared::{CheckoutSessionMode, SubscriptionStatus};

use super::client::Stripe;
use super::mapping::{map_error, timestamp};
use super::provider::{reference_metadata, session};
use crate::error::PaymentError;
use crate::ids::SubscriptionId;
use crate::subscriptions::Subscriptions;
use crate::support::segment;
use crate::types::{
    Checkout, SubscriptionRecord, SubscriptionRequest, SubscriptionState,
};

fn state(status: &SubscriptionStatus) -> Result<SubscriptionState, PaymentError> {
    match status {
        SubscriptionStatus::Active | SubscriptionStatus::Trialing => {
            Ok(SubscriptionState::Active)
        }
        SubscriptionStatus::PastDue | SubscriptionStatus::Unpaid => {
            Ok(SubscriptionState::PastDue)
        }
        SubscriptionStatus::Incomplete | SubscriptionStatus::Paused => {
            Ok(SubscriptionState::Pending)
        }
        SubscriptionStatus::Canceled | SubscriptionStatus::IncompleteExpired => {
            Ok(SubscriptionState::Canceled)
        }
        _ => Err(PaymentError::Provider(
            "unknown subscription status".to_owned(),
        )),
    }
}

#[async_trait]
impl Subscriptions for Stripe {
    async fn start_subscription(
        &self,
        request: &SubscriptionRequest,
    ) -> Result<Checkout, PaymentError> {
        let mut price = self.price(&request.amount, &request.description)?;
        price.recurring = Some(CreateCheckoutSessionLineItemsPriceDataRecurring::new(
            CreateCheckoutSessionLineItemsPriceDataRecurringInterval::Month,
        ));
        let mut subscription = CreateCheckoutSessionSubscriptionData::new();
        subscription.metadata = Some(reference_metadata(request.reference));
        let mut checkout = session(price, request.reference, &request.return_url)
            .mode(CheckoutSessionMode::Subscription)
            .subscription_data(subscription);
        checkout = match &request.buyer.customer {
            Some(customer) => checkout.customer(customer.as_str()),
            None => checkout.customer_email(request.buyer.email.as_str()),
        };
        self.open(checkout, request.reference, request.buyer.customer.clone())
            .await
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<SubscriptionRecord, PaymentError> {
        let subscription = RetrieveSubscription::new(segment(id.as_str())?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let status = state(&subscription.status)?;
        let renews =
            status != SubscriptionState::Canceled && !subscription.cancel_at_period_end;
        Ok(SubscriptionRecord {
            id: id.clone(),
            status,
            next_billing_at: subscription
                .items
                .data
                .first()
                .filter(|_| renews)
                .map(|item| timestamp(item.current_period_end)),
        })
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        UpdateSubscription::new(segment(id.as_str())?)
            .cancel_at_period_end(true)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }
}
