use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, PaymentMethodId};
use crate::types::{CardUpdate, SavedCard, SetupSession};

#[async_trait]
pub trait PaymentMethods: Send + Sync {
    /// Starts card entry in the browser. The backend never receives the card number.
    async fn begin_card_setup(
        &self,
        customer: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<SetupSession, PaymentError>;

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError>;

    async fn update_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        update: &CardUpdate,
        key: &IdempotencyKey,
    ) -> Result<SavedCard, PaymentError>;

    async fn set_default_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError>;

    async fn remove_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError>;
}
