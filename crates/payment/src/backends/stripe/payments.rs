use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_core::payment_intent::{
    CancelPaymentIntent, CreatePaymentIntent, CreatePaymentIntentAutomaticPaymentMethods,
    CreatePaymentIntentAutomaticPaymentMethodsAllowRedirects, RetrievePaymentIntent,
};
use stripe_core::refund::CreateRefund;
use stripe_shared::PaymentIntentStatus;

use super::client::{Stripe, strategy};
use super::mapping::{
    chargeable_minor_units, currency_to_stripe, map_error, metadata_to_stripe,
    money_from_stripe, timestamp,
};
use crate::error::PaymentError;
use crate::ids::{IdempotencyKey, PaymentId, RefundId};
use crate::money::Money;
use crate::traits::Payments;
use crate::types::{
    ClientSecret, Payment, PaymentRequest, PaymentStatus, Refund, RefundStatus,
};

fn payment_status(status: &PaymentIntentStatus) -> PaymentStatus {
    match status {
        PaymentIntentStatus::Canceled => PaymentStatus::Canceled,
        PaymentIntentStatus::Processing => PaymentStatus::Processing,
        PaymentIntentStatus::RequiresAction => PaymentStatus::RequiresAction,
        PaymentIntentStatus::Succeeded => PaymentStatus::Succeeded,
        PaymentIntentStatus::RequiresPaymentMethod => {
            PaymentStatus::RequiresPaymentMethod
        }
        _ => PaymentStatus::Processing,
    }
}

fn to_payment(intent: stripe_shared::PaymentIntent) -> Result<Payment, PaymentError> {
    let amount = money_from_stripe(intent.amount, &intent.currency)?;
    Ok(Payment {
        id: PaymentId::new(intent.id.as_str()),
        amount,
        status: payment_status(&intent.status),
        client_secret: intent.client_secret.map(ClientSecret::new),
        created_at: timestamp(intent.created),
    })
}

fn refund_status(status: Option<&str>) -> RefundStatus {
    match status {
        Some("succeeded") => RefundStatus::Succeeded,
        Some("failed") => RefundStatus::Failed,
        Some("canceled") => RefundStatus::Canceled,
        _ => RefundStatus::Pending,
    }
}

#[async_trait]
impl Payments for Stripe {
    async fn create_payment(
        &self,
        request: &PaymentRequest,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let currency = currency_to_stripe(request.amount.currency())?;
        let mut payment_methods = CreatePaymentIntentAutomaticPaymentMethods::new(true);
        payment_methods.allow_redirects =
            Some(CreatePaymentIntentAutomaticPaymentMethodsAllowRedirects::Never);
        let mut builder = CreatePaymentIntent::new(minor_units, currency)
            .customer(request.customer.as_str())
            .automatic_payment_methods(payment_methods);
        if let Some(metadata) = metadata_to_stripe(&request.metadata) {
            builder = builder.metadata(metadata);
        }
        if let Some(card) = &request.payment_method {
            builder = builder.payment_method(card.as_str()).confirm(true);
        }
        if let Some(description) = &request.description {
            builder = builder.description(description);
        }
        if let Some(return_url) = &request.return_url {
            builder = builder.return_url(return_url.as_str());
        }
        let intent = builder
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_payment(intent)
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<Payment, PaymentError> {
        let intent = RetrievePaymentIntent::new(id.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_payment(intent)
    }

    async fn cancel_payment(
        &self,
        id: &PaymentId,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        let intent = CancelPaymentIntent::new(id.as_str())
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_payment(intent)
    }

    async fn refund_payment(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        key: &IdempotencyKey,
    ) -> Result<Refund, PaymentError> {
        let mut builder = CreateRefund::new().payment_intent(id.as_str());
        if let Some(amount) = amount {
            builder =
                builder.amount(chargeable_minor_units(amount, self.max_minor_units)?);
        }
        let refund = builder
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(Refund {
            id: RefundId::new(refund.id.as_str()),
            payment: id.clone(),
            amount: money_from_stripe(refund.amount, &refund.currency)?,
            status: refund_status(refund.status.as_deref()),
        })
    }
}
