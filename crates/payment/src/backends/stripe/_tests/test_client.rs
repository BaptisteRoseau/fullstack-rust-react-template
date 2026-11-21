use super::*;

#[test]
fn accepts_a_test_key_in_test_mode() {
    let result = check_key_matches_mode("sk_test_abc", false);
    assert!(result.is_ok(), "expected Ok, got {result:?}");
}

#[test]
fn accepts_a_restricted_live_key_in_live_mode() {
    let result = check_key_matches_mode("rk_live_abc", true);
    assert!(result.is_ok(), "expected Ok, got {result:?}");
}

#[test]
fn refuses_a_live_key_in_test_mode() {
    let result = check_key_matches_mode("sk_live_abc", false);
    assert!(
        matches!(result, Err(PaymentError::Config(_))),
        "expected a Config error, got {result:?}"
    );
}

#[test]
fn refuses_a_test_key_in_live_mode() {
    let result = check_key_matches_mode("sk_test_abc", true);
    assert!(
        matches!(result, Err(PaymentError::Config(_))),
        "expected a Config error, got {result:?}"
    );
}

#[test]
fn refuses_a_publishable_key() {
    let result = check_key_matches_mode("pk_test_abc", false);
    assert!(
        matches!(result, Err(PaymentError::Config(_))),
        "expected a Config error, got {result:?}"
    );
}

#[test]
fn error_text_never_contains_the_key() {
    let error = check_key_matches_mode("sk_live_supersecret", false).expect_err("must fail");
    let text = error.to_string();
    assert!(!text.contains("supersecret"), "the error leaked the key: {text}");
}
