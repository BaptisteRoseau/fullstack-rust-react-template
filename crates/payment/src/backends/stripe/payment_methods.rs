use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_core::customer::{
    RetrieveCustomer, RetrieveCustomerReturned, UpdateCustomer,
    UpdateCustomerInvoiceSettings,
};
use stripe_core::setup_intent::{CreateSetupIntent, CreateSetupIntentUsage};
use stripe_payment::payment_method::{
    DetachPaymentMethod, ListPaymentMethod, ListPaymentMethodType, UpdatePaymentMethod,
    UpdatePaymentMethodCard,
};
use stripe_shared::SetupIntentAllowedPaymentMethodTypes;

use super::client::{Stripe, strategy};
use super::mapping::{card_brand, map_error};
use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, PaymentMethodId};
use crate::traits::PaymentMethods;
use crate::types::{CardUpdate, ClientSecret, SavedCard, SetupSession};

fn to_card(
    method: &stripe_shared::PaymentMethod,
    default_id: Option<&str>,
) -> Option<SavedCard> {
    let card = method.card.as_ref()?;
    Some(SavedCard {
        id: PaymentMethodId::new(method.id.as_str()),
        brand: card_brand(&card.brand),
        last4: card.last4.clone(),
        expiry_month: u8::try_from(card.exp_month).ok()?,
        expiry_year: u16::try_from(card.exp_year).ok()?,
        is_default: default_id == Some(method.id.as_str()),
    })
}

impl Stripe {
    async fn default_card_id(
        &self,
        customer: &CustomerId,
    ) -> Result<Option<String>, PaymentError> {
        let retrieved = RetrieveCustomer::new(customer.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let RetrieveCustomerReturned::Customer(customer) = retrieved else {
            return Err(PaymentError::NotFound("customer".to_owned()));
        };
        Ok(customer
            .invoice_settings
            .and_then(|settings| settings.default_payment_method)
            .map(|method| method.id().as_str().to_owned()))
    }
}

#[async_trait]
impl PaymentMethods for Stripe {
    async fn begin_card_setup(
        &self,
        customer: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<SetupSession, PaymentError> {
        let intent = CreateSetupIntent::new()
            .customer(customer.as_str())
            .usage(CreateSetupIntentUsage::OffSession)
            .allowed_payment_method_types(vec![
                SetupIntentAllowedPaymentMethodTypes::Card,
            ])
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let secret = intent.client_secret.ok_or_else(|| {
            PaymentError::Provider("the card setup has no client secret".to_owned())
        })?;
        Ok(SetupSession {
            client_secret: ClientSecret::new(secret),
        })
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let default_id = self.default_card_id(customer).await?;
        let methods = ListPaymentMethod::new()
            .customer(customer.as_str())
            .type_(ListPaymentMethodType::Card)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(methods
            .data
            .iter()
            .filter_map(|method| to_card(method, default_id.as_deref()))
            .collect())
    }

    async fn update_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        update: &CardUpdate,
        key: &IdempotencyKey,
    ) -> Result<SavedCard, PaymentError> {
        if update
            .expiry_month
            .is_some_and(|month| !(1..=12).contains(&month))
        {
            return Err(PaymentError::InvalidState(
                "expiry month must be between 1 and 12".to_owned(),
            ));
        }
        let mut card = UpdatePaymentMethodCard::new();
        card.exp_month = update.expiry_month.map(i64::from);
        card.exp_year = update.expiry_year.map(i64::from);
        let method = UpdatePaymentMethod::new(id.as_str())
            .card(card)
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let default_id = self.default_card_id(customer).await?;
        to_card(&method, default_id.as_deref())
            .ok_or_else(|| PaymentError::InvalidState(format!("{id} is not a card")))
    }

    async fn set_default_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        let mut settings = UpdateCustomerInvoiceSettings::new();
        settings.default_payment_method = Some(id.as_str().to_owned());
        UpdateCustomer::new(customer.as_str())
            .invoice_settings(settings)
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }

    async fn remove_card(
        &self,
        _customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        DetachPaymentMethod::new(id.as_str())
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }
}
