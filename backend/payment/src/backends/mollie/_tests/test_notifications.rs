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

#[test]
fn links_a_renewal_to_its_subscription() {
    let renewal: RemotePayment = serde_json::from_value(json!({
        "id": "tr_2",
        "status": "paid",
        "amount": {"value": "9.00", "currency": "EUR"},
        "customerId": "cst_1",
        "subscriptionId": "sub_2",
    }))
    .expect("the payment should parse");

    let record = to_record(&renewal);

    assert!(
        matches!(&record, Ok(record) if record.subscription == Some(composite_subscription("cst_1", "sub_2"))),
        "expected the subscription of cst_1, got {record:?}"
    );
}

#[test]
fn links_the_first_payment_to_the_started_subscription() {
    let record = to_record(&payment("paid", "first")).expect("the payment should map");
    let mut events = vec![ProviderEvent::Payment(record)];
    let started = ProviderEvent::SubscriptionStarted {
        subscription: composite_subscription("cst_1", "sub_2"),
        customer: None,
        reference: None,
    };

    link_first_payment(&mut events, &started);

    assert!(
        matches!(events.as_slice(), [ProviderEvent::Payment(record)] if record.subscription.is_some()),
        "expected a linked payment, got {events:?}"
    );
}
