use super::*;

#[test]
fn derives_the_same_key_for_the_same_operation() {
    let order = Uuid::new_v4();
    let first = IdempotencyKey::from_operation("charge", order);
    let second = IdempotencyKey::from_operation("charge", order);
    assert_eq!(first, second, "first={first:?} second={second:?}");
}

#[test]
fn derives_other_keys_for_other_operations() {
    let order = Uuid::new_v4();
    let charge = IdempotencyKey::from_operation("charge", order);
    let refund = IdempotencyKey::from_operation("refund", order);
    assert_ne!(charge, refund, "charge={charge:?} refund={refund:?}");
}

#[test]
fn generates_a_new_key_each_time() {
    let first = IdempotencyKey::generate();
    let second = IdempotencyKey::generate();
    assert_ne!(first, second, "first={first:?} second={second:?}");
}

#[test]
fn serializes_an_id_as_a_bare_string() {
    let id = CustomerId::new("cus_1");
    let json = serde_json::to_string(&id).expect("serialization failed");
    assert_eq!(json, r#""cus_1""#, "json was {json}");
}
