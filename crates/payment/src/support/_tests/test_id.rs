use super::*;

#[test]
fn refuses_a_segment_that_changes_the_path() {
    let result = segment("../customers");

    assert!(
        matches!(result, Err(PaymentError::NotFound(_))),
        "expected NotFound, got {result:?}"
    );
}
