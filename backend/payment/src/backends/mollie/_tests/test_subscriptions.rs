use serde_json::json;

use super::*;

#[test]
fn plans_no_charge_for_a_canceled_subscription() {
    let remote = serde_json::from_value(
        json!({"status": "canceled", "nextPaymentDate": "2026-05-01"}),
    )
    .expect("the subscription should parse");

    let record = to_record(SubscriptionId::new("cst_1--sub_2"), remote);

    assert!(
        matches!(&record, Ok(record) if record.next_billing_at.is_none()),
        "expected no next charge, got {record:?}"
    );
}
