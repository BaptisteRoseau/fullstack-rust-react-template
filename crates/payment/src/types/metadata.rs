use std::collections::BTreeMap;

use crate::error::PaymentError;

const MAX_ENTRIES: usize = 50;
const MAX_KEY_CHARS: usize = 40;
const MAX_VALUE_CHARS: usize = 500;

/// Free-form key/value pairs sent to the provider. Must never hold personal data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata(BTreeMap<String, String>);

impl Metadata {
    pub fn new(entries: BTreeMap<String, String>) -> Result<Self, PaymentError> {
        if entries.len() > MAX_ENTRIES {
            return Err(PaymentError::InvalidMetadata(format!(
                "at most {MAX_ENTRIES} entries, got {}",
                entries.len()
            )));
        }
        for (key, value) in &entries {
            if key.is_empty() || key.chars().count() > MAX_KEY_CHARS {
                return Err(PaymentError::InvalidMetadata(format!(
                    "key length must be 1 to {MAX_KEY_CHARS} characters"
                )));
            }
            if value.chars().count() > MAX_VALUE_CHARS {
                return Err(PaymentError::InvalidMetadata(format!(
                    "value of `{key}` is longer than {MAX_VALUE_CHARS} characters"
                )));
            }
        }
        Ok(Self(entries))
    }

    pub fn entries(&self) -> &BTreeMap<String, String> {
        &self.0
    }
}

test_utils::tests_file!("_tests/test_metadata.rs");
