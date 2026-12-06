use super::*;

fn answer(billing: &str, status: &str) -> Answer {
    serde_json::from_value(json!({
        "orderStatus": status,
        "orderDetails": {"orderId": "order1"},
        "transactions": [{
            "uuid": "u1",
            "amount": 900,
            "currency": "EUR",
            "detailedStatus": "AUTHORISED",
            "operationType": "DEBIT",
            "creationDate": "2026-01-15T12:00:00+00:00",
            "paymentMethodToken": "card1",
            "metadata": {"reference": Uuid::nil(), "billing": billing},
        }],
    }))
    .expect("the answer should parse")
}

#[test]
fn starts_a_subscription_after_a_paid_monthly_order() {
    let answer = answer("monthly", "PAID");

    let pending = subscription_to_start(&answer);

    assert!(
        pending.is_some_and(|pending| pending.card == "card1"),
        "expected a subscription on card1"
    );
}

#[test]
fn starts_nothing_for_an_unpaid_order() {
    let answer = answer("monthly", "UNPAID");

    let pending = subscription_to_start(&answer);

    assert!(pending.is_none(), "an unpaid order must not subscribe");
}

#[test]
fn links_a_renewal_to_its_subscription() {
    let mut renewal = serde_json::to_value(json!({
        "orderStatus": "PAID",
        "orderDetails": {"orderId": "order1"},
        "transactions": [{
            "uuid": "u2",
            "amount": 900,
            "currency": "EUR",
            "detailedStatus": "AUTHORISED",
            "creationDate": "2026-02-15T12:00:00+00:00",
            "paymentMethodToken": "card1",
        }],
    }))
    .expect("the answer should serialize");
    renewal["transactions"][0]["transactionDetails"] =
        json!({"subscriptionDetails": {"subscriptionId": "sub1"}});
    let answer = serde_json::from_value(renewal).expect("the answer should parse");

    let event = to_event(&answer);

    assert!(
        matches!(&event, Ok(ProviderEvent::Payment(record)) if record.subscription == Some(composite_subscription("card1", "sub1"))),
        "expected the subscription of card1, got {event:?}"
    );
}
