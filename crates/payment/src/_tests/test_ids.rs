use super::*;

#[test]
fn serializes_an_id_as_a_bare_string() {
    let id = CustomerId::new("cus_1");
    let json = serde_json::to_string(&id).expect("serialization failed");
    assert_eq!(json, r#""cus_1""#, "json was {json}");
}

#[test]
fn parses_a_provider_id() {
    let id = PaymentId::parse("pi_1Abc23").expect("a plain id should parse");
    assert_eq!(id.as_str(), "pi_1Abc23", "parsed {id}");
}

#[test]
fn refuses_an_id_that_could_change_a_request_path() {
    for hostile in ["", "pi_1/../customers", "pi_1?expand=x", "in 1", "../x", "pi_1\n"] {
        let result = PaymentId::parse(hostile);
        assert!(
            matches!(result, Err(crate::error::PaymentError::NotFound(_))),
            "{hostile:?} must be refused, got {result:?}"
        );
    }
}

#[test]
fn refuses_an_id_that_is_too_long() {
    let result = PaymentId::parse(&"a".repeat(MAX_ID_LENGTH + 1));
    assert!(result.is_err(), "a 256 character id must be refused, got {result:?}");
}

#[test]
fn accepts_a_hyphen() {
    let result = SubscriptionId::parse("I-BW452GLLEP1G");
    assert!(result.is_ok(), "PayPal ids hold hyphens, got {result:?}");
}
