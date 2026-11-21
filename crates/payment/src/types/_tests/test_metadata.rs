use super::*;

fn entries(count: usize) -> BTreeMap<String, String> {
    (0..count).map(|index| (format!("key{index}"), "value".to_owned())).collect()
}

#[test]
fn accepts_the_largest_allowed_metadata() {
    let result = Metadata::new(entries(MAX_ENTRIES));
    assert!(result.is_ok(), "50 entries should pass, got {result:?}");
}

#[test]
fn rejects_too_many_entries() {
    let result = Metadata::new(entries(MAX_ENTRIES + 1));
    assert!(
        matches!(result, Err(PaymentError::InvalidMetadata(_))),
        "51 entries should fail, got {result:?}"
    );
}

#[test]
fn rejects_an_empty_key() {
    let result = Metadata::new(BTreeMap::from([(String::new(), "value".to_owned())]));
    assert!(
        matches!(result, Err(PaymentError::InvalidMetadata(_))),
        "an empty key should fail, got {result:?}"
    );
}

#[test]
fn rejects_a_value_over_the_limit() {
    let long_value = "x".repeat(MAX_VALUE_CHARS + 1);
    let result = Metadata::new(BTreeMap::from([("key".to_owned(), long_value)]));
    assert!(
        matches!(result, Err(PaymentError::InvalidMetadata(_))),
        "a 501 character value should fail, got {result:?}"
    );
}
