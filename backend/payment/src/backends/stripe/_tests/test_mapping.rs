use super::*;
use crate::money::iso;

#[test]
fn converts_cents_both_ways() {
    let currency = currency_to_stripe(iso::USD).expect("usd is supported");
    let money = money_from_stripe(1999, &currency).expect("conversion failed");
    assert_eq!(money.try_to_minor_units(), Ok(1999), "money was {money:?}");
    assert_eq!(money.currency().iso_alpha_code, "USD", "money was {money:?}");
}

#[test]
fn respects_zero_decimal_currencies() {
    let currency = currency_to_stripe(iso::JPY).expect("jpy is supported");
    let money = money_from_stripe(500, &currency).expect("conversion failed");
    assert_eq!(money.amount().to_string(), "500", "yen amount was {money:?}");
}

#[test]
fn respects_three_decimal_currencies() {
    let currency = currency_to_stripe(iso::KWD).expect("kwd is supported");
    let money = money_from_stripe(1500, &currency).expect("conversion failed");
    assert_eq!(money.amount().to_string(), "1.500", "dinar amount was {money:?}");
}

#[test]
fn names_known_card_brands() {
    assert_eq!(card_brand("visa"), CardBrand::Visa, "visa");
    assert_eq!(card_brand("amex"), CardBrand::Amex, "amex");
    assert_eq!(card_brand("unionpay"), CardBrand::Other, "unionpay");
}

#[test]
fn maps_decline_codes() {
    assert_eq!(
        decline_code(Some("insufficient_funds")),
        DeclineCode::InsufficientFunds,
        "insufficient_funds"
    );
    assert_eq!(decline_code(None), DeclineCode::Generic, "no code");
    assert_eq!(
        decline_code(Some("do_not_honor")),
        DeclineCode::Other("do_not_honor".to_owned()),
        "do_not_honor"
    );
}

#[test]
fn reports_a_network_failure_as_unavailable() {
    let error = map_error(StripeError::ClientError("connection reset".to_owned()));
    assert!(matches!(error, PaymentError::Unavailable), "got {error:?}");
    let error = map_error(StripeError::Timeout);
    assert!(matches!(error, PaymentError::Unavailable), "got {error:?}");
}
