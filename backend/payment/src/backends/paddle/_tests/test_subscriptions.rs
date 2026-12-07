use super::*;

#[test]
fn plans_no_charge_once_a_cancellation_is_scheduled() {
    let remote = serde_json::from_value(json!({
        "status": "active",
        "next_billed_at": "2026-05-01T00:00:00Z",
        "scheduled_change": {"action": "cancel"},
    }))
    .expect("the subscription should parse");

    let record = to_record(SubscriptionId::new("sub_1"), remote);

    assert!(
        matches!(&record, Ok(record) if record.next_billing_at.is_none()),
        "expected no next charge, got {record:?}"
    );
}
