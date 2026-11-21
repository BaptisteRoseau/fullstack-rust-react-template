use crate::models::PaymentCustomer;

use crate::error::DatabaseError;
use async_trait::async_trait;
use uuid::Uuid;

/// Defines the Database trait interface.
#[async_trait]
pub trait DatabasePaymentCustomer: Send + Sync {
    /// Links a user to its customer at the payment provider. A user holds at most one link:
    /// a second one answers [`DatabaseError::HashCollision`], which tells the caller that
    /// another request linked the user first.
    async fn create_payment_customer(
        &mut self,
        user_id: Uuid,
        provider_customer_id: String,
    ) -> Result<PaymentCustomer, Box<DatabaseError>>;

    async fn read_payment_customer_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<PaymentCustomer, Box<DatabaseError>>;

    async fn read_payment_customer_by_provider_id(
        &self,
        provider_customer_id: &str,
    ) -> Result<PaymentCustomer, Box<DatabaseError>>;
}
