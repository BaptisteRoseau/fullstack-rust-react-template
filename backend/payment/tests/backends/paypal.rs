//! Runs the `PaymentProvider` trait suite against the `PayPal` backend, offline.

use std::collections::BTreeMap;
use std::sync::Arc;

use payment::backends::{PayPal, PayPalSettings};
use secrecy::SecretString;
use test_trait::{Runtime, TestSuite, Trial};
use trait_tests::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(OfflineFixture);

struct OfflineFixture {
    provider: Arc<PayPal>,
}

impl TestSuite for OfflineFixture {
    async fn start() -> Self {
        let provider = PayPal::new(PayPalSettings {
            client_id: "offline".to_owned(),
            client_secret: SecretString::from("offline".to_owned()),
            webhook_id: Some("webhook".to_owned()),
            monthly_plan_id: None,
            live_mode: false,
            max_minor_units: 1_000_000,
            base_url: Some(UNREACHABLE_URL.to_owned()),
        })
        .expect("failed to build the PayPal backend");
        Self {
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

impl ProviderAgent for OfflineFixture {
    fn unhandled_notification(&self) -> Option<(BTreeMap<String, String>, Vec<u8>)> {
        None
    }
}

const UNREACHABLE_URL: &str = "http://127.0.0.1:9";
const IGNORED_TRIALS: [&str; 2] = [
    "accepts_a_signed_notification_it_does_not_handle",
    "rejects_a_tampered_notification",
];
