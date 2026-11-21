use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_core::customer::{
    CreateCustomer, DeleteCustomer, RetrieveCustomer, RetrieveCustomerReturned,
};

use super::client::{Stripe, strategy};
use super::mapping::{map_error, metadata_from_stripe, metadata_to_stripe};
use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey};
use crate::traits::Customers;
use crate::types::{Customer, NewCustomer};

fn to_customer(customer: stripe_shared::Customer) -> Customer {
    Customer {
        id: CustomerId::new(customer.id.as_str()),
        email: customer.email.unwrap_or_default(),
        name: customer.name,
        metadata: metadata_from_stripe(customer.metadata.as_ref()),
    }
}

#[async_trait]
impl Customers for Stripe {
    async fn create_customer(
        &self,
        customer: &NewCustomer,
        key: &IdempotencyKey,
    ) -> Result<Customer, PaymentError> {
        let mut request = CreateCustomer::new().email(&customer.email);
        if let Some(metadata) = metadata_to_stripe(&customer.metadata) {
            request = request.metadata(metadata);
        }
        if let Some(name) = &customer.name {
            request = request.name(name);
        }
        let created = request
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(to_customer(created))
    }

    async fn get_customer(&self, id: &CustomerId) -> Result<Customer, PaymentError> {
        let customer = RetrieveCustomer::new(id.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        match customer {
            RetrieveCustomerReturned::Customer(customer) => Ok(to_customer(customer)),
            _ => Err(PaymentError::NotFound(format!("customer {id}"))),
        }
    }

    async fn delete_customer(
        &self,
        id: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        DeleteCustomer::new(id.as_str())
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        Ok(())
    }
}
