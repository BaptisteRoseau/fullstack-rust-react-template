use chrono::TimeZone;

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
fn bills_the_last_day_when_the_month_is_short() {
    let start = Utc
        .with_ymd_and_hms(2026, 1, 31, 12, 0, 0)
        .single()
        .expect("the date should exist");

    let rule = monthly_rule(start);

    assert!(rule.contains("BYSETPOS=-1"), "got {rule}");
}
