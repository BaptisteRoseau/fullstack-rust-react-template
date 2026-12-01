use super::*;

#[cfg(any(feature = "paypal", feature = "mollie"))]
#[test]
fn writes_cents_with_a_dot() {
    let amount = Money::from_minor(5, crate::money::iso::EUR);

    let written = to_decimal(5, &amount);

    assert_eq!(written, "0.05", "got {written}");
}

#[cfg(any(feature = "paypal", feature = "mollie"))]
#[test]
fn reads_a_decimal_amount_in_a_comma_currency() {
    let read = from_decimal("1234.50", "EUR");

    assert!(
        matches!(&read, Ok(money) if money.try_to_minor_units().ok() == Some(123_450)),
        "expected 123450 cents, got {read:?}"
    );
}

#[test]
fn refuses_an_amount_above_the_maximum() {
    let amount = Money::from_minor(101, crate::money::iso::EUR);

    let result = chargeable_minor_units(&amount, 100);

    assert!(
        matches!(result, Err(PaymentError::AmountTooLarge)),
        "expected AmountTooLarge, got {result:?}"
    );
}
