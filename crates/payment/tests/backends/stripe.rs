//! Runs the `PaymentGateway` contract suite against the `Stripe` backend, served by stripe-mock.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use payment::backends::{Stripe, StripeSettings};
use payment::ids::{CustomerId, PaymentMethodId};
use secrecy::SecretString;
use stripe_webhook::Webhook;
use test_trait::{Runtime, TestSuite, Trial};
use testcontainers::core::ContainerPort::Tcp;
use testcontainers::core::WaitFor;
use testcontainers::{ContainerAsync, GenericImage, runners::AsyncRunner};
use trait_tests::agent::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(StripeMockFixture);

struct StripeMockFixture {
    _container: ContainerAsync<GenericImage>,
    gateway: Arc<Stripe>,
}

impl TestSuite for StripeMockFixture {
    async fn start() -> Self {
        let container = GenericImage::new(STRIPE_MOCK_IMAGE, STRIPE_MOCK_TAG)
            .with_exposed_port(Tcp(STRIPE_MOCK_PORT))
            .with_wait_for(WaitFor::message_on_stdout("Listening for HTTP"))
            .start()
            .await
            .expect("failed to start the stripe-mock container");
        let port = container
            .get_host_port_ipv4(STRIPE_MOCK_PORT)
            .await
            .expect("failed to get the stripe-mock port");
        let gateway = Stripe::new(StripeSettings {
            secret_key: SecretString::from("sk_test_stripemockfixturekey123".to_owned()),
            webhook_secret: Some(SecretString::from(WEBHOOK_SECRET.to_owned())),
            live_mode: false,
            max_minor_units: 1_000_000,
            base_url: Some(format!("http://127.0.0.1:{port}")),
        })
        .expect("failed to build the Stripe backend");
        Self {
            _container: container,
            gateway: Arc::new(gateway),
        }
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        trait_tests::contract::suite::trials_shared(rt, Arc::clone(&self.gateway), self)
            .into_iter()
            .map(|trial| {
                let ignored = IGNORED_TRIALS.contains(&trial.name());
                trial.with_ignored_flag(ignored)
            })
            .collect()
    }
}

#[async_trait]
impl ProviderAgent for StripeMockFixture {
    async fn attach_card(&self, _customer: &CustomerId) -> PaymentMethodId {
        panic!(
            "stripe-mock keeps no state, so the stateful suite does not run against it"
        )
    }

    fn sign_webhook(&self, payload: &[u8], age_seconds: i64) -> String {
        let body = std::str::from_utf8(payload).expect("the payload is UTF-8");
        Webhook::generate_test_header(body, WEBHOOK_SECRET, Some(now() - age_seconds))
    }

    fn unknown_event_payload(&self, event_id: &str) -> Vec<u8> {
        format!(
            r#"{{"id":"{event_id}","object":"event","created":1700000000,"livemode":false,"pending_webhooks":0,"type":"unknown.kind","data":{{"object":{{}}}}}}"#
        )
        .into_bytes()
    }
}

const STRIPE_MOCK_IMAGE: &str = "stripe/stripe-mock";
const STRIPE_MOCK_TAG: &str = "v0.206.0";
const STRIPE_MOCK_PORT: u16 = 12111;
const IGNORED_TRIALS: [&str; 1] = ["creates_a_subscription"];
const WEBHOOK_SECRET: &str = "whsec_stripe_mock";

fn now() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_secs();
    i64::try_from(seconds).expect("timestamp fits in i64")
}
