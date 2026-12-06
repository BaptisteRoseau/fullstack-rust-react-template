use super::*;

#[test]
fn reads_a_failing_active_subscription_as_past_due() {
    let remote = serde_json::from_value(json!({
        "status": "ACTIVE",
        "billing_info": {"failed_payments_count": 1},
    }))
    .expect("the subscription should parse");

    let record = to_record(SubscriptionId::new("I-1"), remote);

    assert!(
        matches!(&record, Ok(record) if record.status == SubscriptionState::PastDue),
        "expected PastDue, got {record:?}"
    );
}
