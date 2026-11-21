use super::*;

#[test]
fn hides_every_kind_of_provider_key() {
    let message = "Invalid key sk_live_abc123 and rk_test_x or whsec_y plus pk_live_z";
    let cleaned = sanitize_provider_message(message);
    assert_eq!(
        cleaned, "Invalid key [redacted] and [redacted] or [redacted] plus [redacted]",
        "cleaned message was {cleaned:?}"
    );
}

#[test]
fn keeps_a_message_without_secrets() {
    let message = "No such customer: cus_123";
    let cleaned = sanitize_provider_message(message);
    assert_eq!(cleaned, message, "cleaned message was {cleaned:?}");
}

#[test]
fn money_errors_name_the_cause() {
    let error = PaymentError::from(MoneyError::PrecisionLoss);
    let text = error.to_string();
    assert!(
        text.starts_with("Invalid amount"),
        "expected an amount error, got {text:?}"
    );
}
