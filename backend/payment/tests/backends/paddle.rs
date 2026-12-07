//! Runs the `PaymentProvider` trait suite against the `Paddle` backend, offline.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use payment::backends::{Paddle, PaddleSettings};
use secrecy::SecretString;
use sha2::Sha256;
use test_trait::{Runtime, TestSuite, Trial};
use trait_tests::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(OfflineFixture);

struct OfflineFixture {
    provider: Arc<Paddle>,
}

impl TestSuite for OfflineFixture {
    async fn start() -> Self {
        let provider = Paddle::new(PaddleSettings {
            api_key: SecretString::from("offline".to_owned()),
            webhook_secret: Some(SecretString::from(SECRET.to_owned())),
            live_mode: false,
            tax_category: "saas".to_owned(),
            max_minor_units: 1_000_000,
            base_url: Some(UNREACHABLE_URL.to_owned()),
        })
        .expect("failed to build the Paddle backend");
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
        let body = r#"{"event_id":"evt_1","event_type":"SIGNED","data":{}}"#;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock is after 1970")
            .as_secs();
        let signature = sign(SECRET.as_bytes(), format!("{timestamp}:{body}").as_bytes());
        let header = format!("ts={timestamp};h1={}", hex::encode(signature));
        Some((
            BTreeMap::from([("Paddle-Signature".to_owned(), header)]),
            body.as_bytes().to_vec(),
        ))
    }
}

const UNREACHABLE_URL: &str = "http://127.0.0.1:9";
const IGNORED_TRIALS: [&str; 0] = [];
const SECRET: &str = "pdl_ntfset_offline";

fn sign(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("hmac accepts any key size");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}
