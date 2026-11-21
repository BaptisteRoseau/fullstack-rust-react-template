//! Runs the `PaymentGateway` trait suite against the `InMemoryPayments` double.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use payment::ids::{CustomerId, PaymentMethodId};
use payment::testing::{DEFAULT_WEBHOOK_SECRET, InMemoryPayments, sign_webhook};
use payment::types::CardBrand;
use test_trait::{Runtime, TestSuite, Trial};
use trait_tests::agent::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(InMemoryFixture);

struct InMemoryFixture {
    gateway: Arc<InMemoryPayments>,
}

impl TestSuite for InMemoryFixture {
    async fn start() -> Self {
        Self {
            gateway: Arc::new(InMemoryPayments::default()),
        }
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        let mut trials = trait_tests::contract::suite::trials_shared(
            Arc::clone(&rt),
            Arc::clone(&self.gateway),
            Arc::clone(&self),
        );
        trials.extend(trait_tests::stateful::suite::trials_shared(
            rt,
            Arc::clone(&self.gateway),
            self,
        ));
        trials
    }
}

#[async_trait]
impl ProviderAgent for InMemoryFixture {
    async fn attach_card(&self, customer: &CustomerId) -> PaymentMethodId {
        self.gateway
            .add_card(customer, CardBrand::Visa, "4242", 8, 2030)
            .expect("add_card failed")
    }

    fn sign_webhook(&self, payload: &[u8], age_seconds: i64) -> String {
        sign_webhook(DEFAULT_WEBHOOK_SECRET, now() - age_seconds, payload)
    }

    fn unknown_event_payload(&self, event_id: &str) -> Vec<u8> {
        format!(r#"{{"id":"{event_id}","type":"unknown.kind"}}"#).into_bytes()
    }
}

fn now() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_secs();
    i64::try_from(seconds).expect("timestamp fits in i64")
}
