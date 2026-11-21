use crate::database::{DatabaseApiKey, DatabasePaymentCustomer, DatabaseUser};
use async_trait::async_trait;

/// Defines the Database trait interface.
#[async_trait]
pub trait Database:
    Send + Sync + DatabaseApiKey + DatabaseUser + DatabasePaymentCustomer
{
}

impl<T: Send + Sync + DatabaseApiKey + DatabaseUser + DatabasePaymentCustomer> Database
    for T
{
}
