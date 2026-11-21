use super::*;
use crate::backends::stripe::StripeSettings;
use secrecy::SecretString;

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

#[test]
fn refuses_every_event_when_no_webhook_secret_is_set() {
    let payload = br#"{"id":"evt_1"}"#;
    let forged = stripe_webhook::Webhook::generate_test_header(
        std::str::from_utf8(payload).expect("utf8"),
        "",
        None,
    );

    let result = stripe_without_webhook_secret().parse_event(payload, &forged);

    assert!(
        matches!(result, Err(PaymentError::Config(_))),
        "an event signed with an empty key must not pass, got {result:?}"
    );
}
