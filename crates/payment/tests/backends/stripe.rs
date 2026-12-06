//! Runs the `PaymentProvider` trait suites against the `Stripe` backend, served by stripe-mock.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use payment::backends::{Stripe, StripeSettings};
use secrecy::SecretString;
use stripe_webhook::Webhook;
use test_trait::{Runtime, TestSuite, Trial};
use testcontainers::core::ContainerPort::Tcp;
use testcontainers::core::WaitFor;
use testcontainers::{ContainerAsync, GenericImage, runners::AsyncRunner};
use trait_tests::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(StripeMockFixture);

struct StripeMockFixture {
    _container: ContainerAsync<GenericImage>,
    provider: Arc<Stripe>,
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
        let provider = Stripe::new(StripeSettings {
            secret_key: SecretString::from("sk_test_stripemockfixturekey123".to_owned()),
            webhook_secret: Some(SecretString::from(WEBHOOK_SECRET.to_owned())),
            live_mode: false,
            max_minor_units: 1_000_000,
            base_url: Some(format!("http://127.0.0.1:{port}")),
        })
        .expect("failed to build the Stripe backend");
        Self {
            _container: container,
            provider: Arc::new(provider),
        }
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        let mut trials = trait_tests::suite::trials_shared(
            Arc::clone(&rt),
            Arc::clone(&self.provider),
            Arc::clone(&self),
        );
        trials.extend(trait_tests::subscription_refusals::trials_shared(
            Arc::clone(&rt),
            Arc::clone(&self.provider),
        ));
        trials.extend(trait_tests::calls::trials_shared(
            rt,
            Arc::clone(&self.provider),
        ));
        trials
            .into_iter()
            .map(|trial| {
                let ignored = IGNORED_TRIALS.contains(&trial.name());
                trial.with_ignored_flag(ignored)
            })
            .collect()
    }
}

impl ProviderAgent for StripeMockFixture {
    fn unhandled_notification(&self) -> Option<(BTreeMap<String, String>, Vec<u8>)> {
        let body = r#"{"id":"evt_1","object":"event","created":1700000000,"livemode":false,"pending_webhooks":0,"type":"SIGNED.kind","data":{"object":{}}}"#;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock is after 1970")
            .as_secs();
        let timestamp = i64::try_from(timestamp).expect("the timestamp fits in i64");
        let header = Webhook::generate_test_header(body, WEBHOOK_SECRET, Some(timestamp));
        Some((
            BTreeMap::from([("Stripe-Signature".to_owned(), header)]),
            body.as_bytes().to_vec(),
        ))
    }
}

const STRIPE_MOCK_IMAGE: &str = "stripe/stripe-mock";
const STRIPE_MOCK_TAG: &str = "v0.206.0";
const STRIPE_MOCK_PORT: u16 = 12111;
const IGNORED_TRIALS: [&str; 2] = ["reads_a_subscription", "cancels_a_subscription"];
const WEBHOOK_SECRET: &str = "whsec_stripe_mock";
