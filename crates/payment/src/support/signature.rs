use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::error::PaymentError;

/// Checks an HMAC-SHA256 signature in constant time.
pub fn verify_hmac(
    key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), PaymentError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key)
        .map_err(|_| PaymentError::Config("invalid webhook secret".to_owned()))?;
    mac.update(message);
    mac.verify_slice(signature)
        .map_err(|_| PaymentError::InvalidSignature)
}

#[cfg(any(feature = "paddle", feature = "systempay"))]
pub fn verify_hex_hmac(
    key: &[u8],
    message: &[u8],
    signature: &str,
) -> Result<(), PaymentError> {
    let signature = hex::decode(signature).map_err(|_| PaymentError::InvalidSignature)?;
    verify_hmac(key, message, &signature)
}
