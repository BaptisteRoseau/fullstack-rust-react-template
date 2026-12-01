use super::*;
use crate::types::PaymentState;

fn payment(status: &str, sequence: &str) -> RemotePayment {
    serde_json::from_value(json!({
        "id": "tr_1",
        "status": status,
        "amount": {"value": "9.00", "currency": "EUR"},
        "sequenceType": sequence,
        "metadata": {"reference": Uuid::nil(), "billing": "monthly"},
    }))
    .expect("the payment should parse")
}

#[test]
fn starts_a_subscription_after_a_paid_first_payment() {
    let reference = subscription_to_start(&payment("paid", "first"));

    assert_eq!(reference, Some(Uuid::nil()), "got {reference:?}");
}

#[test]
fn starts_nothing_for_a_renewal() {
    let reference = subscription_to_start(&payment("paid", "recurring"));

    assert_eq!(reference, None, "got {reference:?}");
}

#[test]
fn reads_an_expired_payment_as_failed() {
    let record = to_record(&payment("expired", "oneoff"));

    assert!(
        matches!(&record, Ok(record) if record.status == PaymentState::Failed),
        "expected Failed, got {record:?}"
    );
}

#[test]
fn refuses_a_body_without_a_payment_id() {
    let id = payment_id(b"id=../customers");

    assert!(
        matches!(id, Err(PaymentError::InvalidSignature)),
        "expected a refusal, got {id:?}"
    );
}
