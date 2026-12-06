use serde_json::json;

use super::*;
use crate::types::PaymentState;

#[test]
fn reads_a_completed_transaction() {
    let event = to_event(
        "transaction.completed",
        json!({
            "id": "txn_1",
            "status": "completed",
            "subscription_id": "sub_1",
            "currency_code": "EUR",
            "details": {"totals": {"grand_total": "1200", "total": "1200"}},
        }),
    );

    assert!(
        matches!(&event, Ok(ProviderEvent::Payment(record)) if record.status == PaymentState::Succeeded && record.subscription == Some(SubscriptionId::new("sub_1"))),
        "expected a succeeded payment of sub_1, got {event:?}"
    );
}

#[test]
fn ignores_a_refund_waiting_for_review() {
    let event = to_event(
        "adjustment.created",
        json!({
            "action": "refund",
            "status": "pending_approval",
            "transaction_id": "txn_1",
            "currency_code": "EUR",
            "totals": {"total": "100"},
        }),
    );

    assert!(
        matches!(event, Ok(ProviderEvent::Ignored { .. })),
        "expected Ignored, got {event:?}"
    );
}
