//! Runs the `PaymentProvider` trait suite against the `SystemPay` backend, offline.

use std::collections::BTreeMap;
use std::sync::Arc;

use hmac::{Hmac, KeyInit, Mac};
use payment::backends::{SystemPay, SystemPaySettings};
use secrecy::SecretString;
use sha2::Sha256;
use test_trait::{Runtime, TestSuite, Trial};
use trait_tests::ProviderAgent;
use url::form_urlencoded;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(OfflineFixture);

struct OfflineFixture {
    provider: Arc<SystemPay>,
}

impl TestSuite for OfflineFixture {
    async fn start() -> Self {
        let provider = SystemPay::new(SystemPaySettings {
            shop_id: "12345678".to_owned(),
            password: SecretString::from(PASSWORD.to_owned()),
            live_mode: false,
            max_minor_units: 1_000_000,
            base_url: Some(UNREACHABLE_URL.to_owned()),
        })
        .expect("failed to build the SystemPay backend");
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
        let answer = r#"{"orderStatus":"SIGNED","orderDetails":{"orderId":"order1"}}"#;
        let mut mac = Hmac::<Sha256>::new_from_slice(PASSWORD.as_bytes())
            .expect("hmac accepts any key size");
        mac.update(answer.as_bytes());
        let body = form_urlencoded::Serializer::new(String::new())
            .append_pair("kr-hash", &hex::encode(mac.finalize().into_bytes()))
            .append_pair("kr-hash-algorithm", "sha256_hmac")
            .append_pair("kr-hash-key", "password")
            .append_pair("kr-answer", answer)
            .finish();
        Some((BTreeMap::new(), body.into_bytes()))
    }
}

const UNREACHABLE_URL: &str = "http://127.0.0.1:9";
const IGNORED_TRIALS: [&str; 0] = [];
const PASSWORD: &str = "testpassword_offline";
