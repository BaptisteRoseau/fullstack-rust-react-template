use crate::error::PaymentError;
use crate::types::PaymentEvent;

pub trait Webhooks: Send + Sync {
    /// Takes the raw body, because the signature covers the exact bytes received.
    fn parse_event(
        &self,
        payload: &[u8],
        signature_header: &str,
    ) -> Result<PaymentEvent, PaymentError>;
}
