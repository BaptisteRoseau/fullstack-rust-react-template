use crate::error::PaymentError;
use crate::money::Money;

pub fn chargeable_minor_units(
    amount: &Money,
    max_minor_units: i64,
) -> Result<i64, PaymentError> {
    if !amount.is_positive() {
        return Err(PaymentError::NonPositiveAmount);
    }
    let minor_units = amount.try_to_minor_units()?;
    if minor_units > max_minor_units {
        return Err(PaymentError::AmountTooLarge);
    }
    Ok(minor_units)
}

#[cfg(any(
    feature = "paypal",
    feature = "adyen",
    feature = "mollie",
    feature = "paddle",
    feature = "systempay"
))]
pub fn money(minor_units: i64, currency: &str) -> Result<Money, PaymentError> {
    let code = currency.to_uppercase();
    let iso_currency =
        crate::money::iso::find(&code).ok_or(PaymentError::UnsupportedCurrency(code))?;
    Ok(Money::try_from_minor(minor_units, iso_currency)?)
}

/// Writes an amount as providers expect it, such as `10.00`, whatever the locale.
#[cfg(any(feature = "paypal", feature = "mollie"))]
pub fn to_decimal(minor_units: i64, amount: &Money) -> String {
    let exponent = amount.currency().exponent as usize;
    if exponent == 0 {
        return minor_units.to_string();
    }
    let digits = format!("{:0>width$}", minor_units, width = exponent + 1);
    let (whole, fraction) = digits.split_at(digits.len() - exponent);
    format!("{whole}.{fraction}")
}

#[cfg(any(feature = "paypal", feature = "mollie"))]
pub fn from_decimal(value: &str, currency: &str) -> Result<Money, PaymentError> {
    let invalid = || PaymentError::Provider(format!("unreadable amount `{value}`"));
    let exponent = money(0, currency)?.currency().exponent as usize;
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > exponent {
        return Err(invalid());
    }
    let minor_units = format!("{whole}{fraction:0<exponent$}")
        .parse()
        .map_err(|_| invalid())?;
    money(minor_units, currency)
}

test_utils::tests_file!("_tests/test_amount.rs");
