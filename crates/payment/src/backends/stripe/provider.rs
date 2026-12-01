use std::collections::HashMap;

use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_billing::subscription::UpdateSubscription;
use stripe_checkout::checkout_session::{
    CreateCheckoutSession, CreateCheckoutSessionCustomerCreation,
    CreateCheckoutSessionLineItems, CreateCheckoutSessionLineItemsPriceData,
    CreateCheckoutSessionLineItemsPriceDataRecurring,
    CreateCheckoutSessionLineItemsPriceDataRecurringInterval,
    CreateCheckoutSessionPaymentIntentData,
    CreateCheckoutSessionPaymentIntentDataSetupFutureUsage,
    CreateCheckoutSessionSubscriptionData, ProductData,
};
use stripe_core::payment_intent::{ListPaymentIntent, RetrievePaymentIntent};
use stripe_core::refund::CreateRefund;
use stripe_payment::payment_method::{
    DetachPaymentMethod, ListPaymentMethod, ListPaymentMethodType,
};
use stripe_shared::{CheckoutSessionMode, PaymentIntent, PaymentIntentStatus};
use stripe_types::Expandable;
use url::Url;
use uuid::Uuid;

use super::client::{Stripe, idempotent};
use super::mapping::{
    card_brand, currency_to_stripe, map_error, money_from_stripe, timestamp,
};
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{chargeable_minor_units, segment};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, Page, PaymentPage, PaymentRecord,
    PaymentState, RawNotification, SavedCard,
};

const REFERENCE_KEY: &str = "reference";
const LATEST_CHARGE: &str = "latest_charge";

fn reference_of(metadata: &HashMap<String, String>) -> Option<Uuid> {
    metadata.get(REFERENCE_KEY)?.parse().ok()
}

pub(super) fn to_record(intent: &PaymentIntent) -> Result<PaymentRecord, PaymentError> {
    let refunded = matches!(
        &intent.latest_charge,
        Some(Expandable::Object(charge)) if charge.refunded
    );
    let status = match intent.status {
        PaymentIntentStatus::Succeeded if refunded => PaymentState::Refunded,
        PaymentIntentStatus::Succeeded => PaymentState::Succeeded,
        PaymentIntentStatus::Canceled => PaymentState::Canceled,
        PaymentIntentStatus::RequiresPaymentMethod if intent.latest_charge.is_some() => {
            PaymentState::Failed
        }
        _ => PaymentState::Pending,
    };
    Ok(PaymentRecord {
        id: PaymentId::new(intent.id.as_str()),
        reference: reference_of(&intent.metadata),
        customer: intent
            .customer
            .as_ref()
            .map(|customer| CustomerId::new(customer.id().as_str())),
        subscription: None,
        amount: money_from_stripe(intent.amount, &intent.currency)?,
        status,
        created_at: Some(timestamp(intent.created)),
    })
}

impl Stripe {
    fn checkout_request(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CreateCheckoutSession, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let mut price = CreateCheckoutSessionLineItemsPriceData::new(currency_to_stripe(
            request.amount.currency(),
        )?);
        price.unit_amount = Some(minor_units);
        price.product_data = Some(ProductData::new(request.description.as_str()));
        if request.billing == Billing::Monthly {
            price.recurring =
                Some(CreateCheckoutSessionLineItemsPriceDataRecurring::new(
                    CreateCheckoutSessionLineItemsPriceDataRecurringInterval::Month,
                ));
        }
        let mut item = CreateCheckoutSessionLineItems::new();
        item.price_data = Some(price);
        item.quantity = Some(1);
        let metadata =
            HashMap::from([(REFERENCE_KEY.to_owned(), request.reference.to_string())]);

        let mut session = CreateCheckoutSession::new()
            .line_items(vec![item])
            .success_url(request.return_url.as_str())
            .cancel_url(request.return_url.as_str())
            .client_reference_id(request.reference.to_string());
        session = match &request.buyer.customer {
            Some(customer) => session.customer(customer.as_str()),
            None => session.customer_email(request.buyer.email.as_str()),
        };
        Ok(match request.billing {
            Billing::Once => {
                let mut payment = CreateCheckoutSessionPaymentIntentData::new();
                payment.metadata = Some(metadata);
                payment.setup_future_usage = Some(
                    CreateCheckoutSessionPaymentIntentDataSetupFutureUsage::OnSession,
                );
                if request.buyer.customer.is_none() {
                    session = session
                        .customer_creation(CreateCheckoutSessionCustomerCreation::Always);
                }
                session
                    .mode(CheckoutSessionMode::Payment)
                    .payment_intent_data(payment)
            }
            Billing::Monthly => {
                let mut subscription = CreateCheckoutSessionSubscriptionData::new();
                subscription.metadata = Some(metadata);
                session
                    .mode(CheckoutSessionMode::Subscription)
                    .subscription_data(subscription)
            }
        })
    }
}

#[async_trait]
impl PaymentProvider for Stripe {
    fn name(&self) -> &'static str {
        "stripe"
    }

    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let session = self
            .checkout_request(request)?
            .customize()
            .request_strategy(idempotent(request.reference.to_string())?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let url = session
            .url
            .as_deref()
            .and_then(|url| Url::parse(url).ok())
            .ok_or_else(|| {
                PaymentError::Provider("the session has no checkout page".to_owned())
            })?;
        Ok(Checkout {
            url,
            payment: None,
            customer: request.buyer.customer.clone(),
        })
    }

    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.receive(notification)
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<PaymentRecord, PaymentError> {
        let intent = RetrievePaymentIntent::new(segment(id.as_str())?)
            .expand(vec![LATEST_CHARGE.to_owned()])
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_record(&intent)
    }

    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        reference: Uuid,
    ) -> Result<(), PaymentError> {
        let mut builder = CreateRefund::new().payment_intent(segment(id.as_str())?);
        if let Some(amount) = amount {
            builder =
                builder.amount(chargeable_minor_units(amount, self.max_minor_units)?);
        }
        builder
            .customize()
            .request_strategy(idempotent(reference.to_string())?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        UpdateSubscription::new(segment(id.as_str())?)
            .cancel_at_period_end(true)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let methods = ListPaymentMethod::new()
            .customer(segment(customer.as_str())?)
            .type_(ListPaymentMethodType::Card)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(methods
            .data
            .iter()
            .filter_map(|method| {
                let card = method.card.as_ref()?;
                Some(SavedCard {
                    id: PaymentMethodId::new(method.id.as_str()),
                    brand: card_brand(&card.brand),
                    last4: card.last4.clone(),
                    expiry_month: u8::try_from(card.exp_month).ok()?,
                    expiry_year: u16::try_from(card.exp_year).ok()?,
                })
            })
            .collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        let id = segment(card.as_str())?;
        let cards = self.list_cards(customer).await?;
        if !cards.iter().any(|saved| &saved.id == card) {
            return Err(PaymentError::NotFound(format!("card {card}")));
        }
        DetachPaymentMethod::new(id)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }

    async fn list_payments(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<PaymentPage, PaymentError> {
        let mut builder = ListPaymentIntent::new()
            .customer(segment(customer.as_str())?)
            .expand(vec![format!("data.{LATEST_CHARGE}")])
            .limit(i64::from(page.limit));
        if let Some(cursor) = &page.starting_after {
            builder = builder.starting_after(segment(cursor)?);
        }
        let found = builder.send(&self.client).await.map_err(map_error)?;
        let payments = found
            .data
            .iter()
            .map(to_record)
            .collect::<Result<Vec<_>, _>>()?;
        let next = payments
            .last()
            .filter(|_| found.has_more)
            .map(|payment| payment.id.to_string());
        Ok(PaymentPage { payments, next })
    }
}
