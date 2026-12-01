#[cfg(any(feature = "mollie", feature = "systempay"))]
use super::*;

#[cfg(any(feature = "mollie", feature = "systempay"))]
#[test]
fn splits_a_composite_subscription_id() {
    let id = composite_subscription("cst_1", "sub_2");

    let parts = split_subscription(&id);

    assert!(
        matches!(parts, Ok(("cst_1", "sub_2"))),
        "expected both ids, got {parts:?}"
    );
}
