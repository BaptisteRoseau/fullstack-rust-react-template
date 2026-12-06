use super::*;

#[test]
fn finds_the_payment_of_a_refund() {
    let event = to_event(
        "PAYMENT.CAPTURE.REFUNDED",
        json!({
            "amount": {"value": "2.50", "currency_code": "EUR"},
            "links": [{"rel": "up", "href": "https://api-m.paypal.com/v2/payments/captures/CAP1"}],
        }),
    );

    assert!(
        matches!(&event, Ok(ProviderEvent::Refunded { payment, .. }) if payment.as_str() == "CAP1"),
        "expected a refund of CAP1, got {event:?}"
    );
}

#[test]
fn reads_a_declined_capture_as_failed() {
    let event = to_event(
        "PAYMENT.CAPTURE.DENIED",
        json!({
            "id": "CAP2",
            "status": "DECLINED",
            "amount": {"value": "9.00", "currency_code": "EUR"},
        }),
    );

    assert!(
        matches!(&event, Ok(ProviderEvent::Payment(record)) if record.status == PaymentState::Failed),
        "expected a failed payment, got {event:?}"
    );
}

#[test]
fn links_a_renewal_to_its_subscription() {
    let event = to_event(
        "PAYMENT.SALE.COMPLETED",
        json!({
            "id": "SALE1",
            "amount": {"total": "9.00", "currency": "EUR"},
            "billing_agreement_id": "I-1",
        }),
    );

    assert!(
        matches!(&event, Ok(ProviderEvent::Payment(record)) if record.subscription == Some(SubscriptionId::new("I-1"))),
        "expected the subscription I-1, got {event:?}"
    );
}
