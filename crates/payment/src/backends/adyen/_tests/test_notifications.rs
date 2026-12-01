use super::*;

const KEY: &str = "44782DEF547AAA06C910C43932B1EB0C71FC68D9D0C057550C48EC2ACF6BA056";

/// The vector of Adyen's own library, `adyen-python-api-library`.
fn item(value: i64) -> Item {
    serde_json::from_value(serde_json::json!({
        "pspReference": "7914073381342284",
        "merchantReference": "TestPayment-1407325143704",
        "merchantAccountCode": "TestMerchant",
        "amount": {"currency": "EUR", "value": value},
        "eventCode": "AUTHORISATION",
        "success": "true",
        "additionalData": {"hmacSignature": "coqCmt/IZ4E3CzPvMY8zTjQVL5hYJUiBRg8UU+iCWo0="},
    }))
    .expect("the item should parse")
}

#[test]
fn accepts_the_signature_of_the_official_vector() {
    let key = hex::decode(KEY).expect("the key is hexadecimal");

    let result = item(1130).verify(&key);

    assert!(result.is_ok(), "expected a valid signature, got {result:?}");
}

#[test]
fn rejects_a_changed_amount() {
    let key = hex::decode(KEY).expect("the key is hexadecimal");

    let result = item(1).verify(&key);

    assert!(
        matches!(result, Err(PaymentError::InvalidSignature)),
        "expected InvalidSignature, got {result:?}"
    );
}
