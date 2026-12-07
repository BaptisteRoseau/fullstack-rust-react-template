use super::*;
use crate::money::iso;

fn record(reference: Option<Uuid>) -> PaymentRecord {
    PaymentRecord {
        id: PaymentId::new("pi_1"),
        reference,
        customer: None,
        subscription: None,
        amount: Money::from_minor(900, iso::EUR),
        status: PaymentState::Succeeded,
        created_at: None,
    }
}

#[test]
fn gives_a_renewal_the_reference_of_its_subscription() {
    let reference = Uuid::new_v4();

    let linked = link(record(None), SubscriptionId::new("sub_1"), Some(reference));

    assert_eq!(linked.reference, Some(reference), "got {linked:?}");
    assert_eq!(
        linked.subscription,
        Some(SubscriptionId::new("sub_1")),
        "got {linked:?}"
    );
}

#[test]
fn keeps_the_reference_the_payment_already_has() {
    let own = Uuid::new_v4();

    let linked = link(
        record(Some(own)),
        SubscriptionId::new("sub_1"),
        Some(Uuid::new_v4()),
    );

    assert_eq!(linked.reference, Some(own), "got {linked:?}");
}
