//! What the suites need from a provider and the trait cannot express: acting as the browser
//! that enters a card, and signing a webhook the way the provider would.

use async_trait::async_trait;
use payment::ids::{CustomerId, PaymentMethodId};

#[async_trait]
pub trait ProviderAgent: Send + Sync {
    async fn attach_card(&self, customer: &CustomerId) -> PaymentMethodId;

    fn sign_webhook(&self, payload: &[u8], age_seconds: i64) -> String;

    fn unknown_event_payload(&self, event_id: &str) -> Vec<u8>;
}
