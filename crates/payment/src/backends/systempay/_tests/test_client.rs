use super::*;

#[test]
fn reads_a_refused_card() {
    let error = map_error("ACQ_001", "payment refused");

    assert!(
        matches!(error, PaymentError::CardDeclined(DeclineCode::Generic)),
        "expected a declined card, got {error:?}"
    );
}
