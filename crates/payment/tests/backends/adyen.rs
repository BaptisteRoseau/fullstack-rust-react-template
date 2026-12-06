//! Runs the `PaymentProvider` trait suite against the `Adyen` backend, offline.

use std::collections::BTreeMap;
use std::sync::Arc;

use hmac::{Hmac, KeyInit, Mac};
use payment::backends::{Adyen, AdyenSettings};
use secrecy::SecretString;
use sha2::Sha256;
use test_trait::{Runtime, TestSuite, Trial};
use trait_tests::ProviderAgent;

#[path = "../trait_tests/mod.rs"]
mod trait_tests;

test_trait::test_trait_main!(OfflineFixture);

struct OfflineFixture {
    provider: Arc<Adyen>,
}

impl TestSuite for OfflineFixture {
    async fn start() -> Self {
        let provider = Adyen::new(AdyenSettings {
            api_key: SecretString::from("offline".to_owned()),
            merchant_account: "TestMerchant".to_owned(),
            hmac_key: Some(SecretString::from(HMAC_KEY.to_owned())),
            live_mode: false,
            max_minor_units: 1_000_000,
            base_url: Some(UNREACHABLE_URL.to_owned()),
        })
        .expect("failed to build the Adyen backend");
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
        trials.extend(trait_tests::no_subscriptions::trials_shared(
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
        let body = concat!(
            r#"{"notificationItems":[{"NotificationRequestItem":{"#,
            r#""pspReference":"7914073381342284","#,
            r#""merchantReference":"TestPayment-1407325143704","#,
            r#""merchantAccountCode":"TestMerchant","#,
            r#""amount":{"currency":"EUR","value":1130},"#,
            r#""eventCode":"SIGNED","success":"true","#,
            r#""additionalData":{"hmacSignature":"SIGNATURE"}}}]}"#,
        );
        let signed = "7914073381342284::TestMerchant:TestPayment-1407325143704:1130:EUR:SIGNED:true";
        let key = hex::decode(HMAC_KEY).expect("the key is hexadecimal");
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&key).expect("hmac accepts any key size");
        mac.update(signed.as_bytes());
        let signature = base64(&mac.finalize().into_bytes());
        let body = body.replace("\"SIGNATURE\"", &format!("\"{signature}\""));
        Some((BTreeMap::new(), body.into_bytes()))
    }
}

const UNREACHABLE_URL: &str = "http://127.0.0.1:9";
const IGNORED_TRIALS: [&str; 0] = [];
const HMAC_KEY: &str = "44782DEF547AAA06C910C43932B1EB0C71FC68D9D0C057550C48EC2ACF6BA056";

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let mut block = [0u8; 4];
        block[1..=chunk.len()].copy_from_slice(chunk);
        let value = u32::from_be_bytes(block);
        for index in 0..4 {
            if index <= chunk.len() {
                let symbol = (value >> (18 - 6 * index)) & 0x3f;
                text.push(char::from(ALPHABET[symbol as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}
