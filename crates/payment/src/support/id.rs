use crate::error::PaymentError;
use crate::ids::is_well_formed;

/// An id that is safe to put in a request path or query.
pub fn segment(id: &str) -> Result<&str, PaymentError> {
    if is_well_formed(id) {
        return Ok(id);
    }
    Err(PaymentError::NotFound("malformed id".to_owned()))
}

test_utils::tests_file!("_tests/test_id.rs");
