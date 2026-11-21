use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey};
use crate::types::{Customer, NewCustomer};

#[async_trait]
pub trait Customers: Send + Sync {
    async fn create_customer(
        &self,
        customer: &NewCustomer,
        key: &IdempotencyKey,
    ) -> Result<Customer, PaymentError>;

    async fn get_customer(&self, id: &CustomerId) -> Result<Customer, PaymentError>;

    async fn delete_customer(
        &self,
        id: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError>;
}
