use std::collections::BTreeMap;

use secrecy::SecretString;

use super::*;
use crate::backends::StripeSettings;

fn stripe_without_webhook_secret() -> Stripe {
    Stripe::new(StripeSettings {
        secret_key: SecretString::from("sk_test_abc".to_owned()),
        webhook_secret: None,
        live_mode: false,
        max_minor_units: 1_000,
        base_url: None,
    })
    .expect("building the backend")
}

#[tokio::test]
async fn refuses_every_event_when_no_webhook_secret_is_set() {
    let body = r#"{"id":"evt_1"}"#;
    let forged = Webhook::generate_test_header(body, "", None);
    let headers = BTreeMap::from([(SIGNATURE_HEADER.to_owned(), forged)]);

    let result = stripe_without_webhook_secret()
        .receive(&RawNotification {
            headers: &headers,
            body: body.as_bytes(),
        })
        .await;

    assert!(
        matches!(result, Err(PaymentError::Config(_))),
        "an event signed with an empty key must not pass, got {result:?}"
    );
}
