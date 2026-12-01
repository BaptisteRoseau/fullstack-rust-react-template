use secrecy::ExposeSecret;
use serde::Deserialize;

use super::base64;
use super::client::Adyen;
use crate::error::PaymentError;
use crate::ids::{CustomerId, EventId, PaymentId};
use crate::support::{money, verify_hmac};
use crate::types::{Notification, PaymentRecord, PaymentState, ProviderEvent};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Body {
    notification_items: Vec<Wrapper>,
}

#[derive(Deserialize)]
struct Wrapper {
    #[serde(rename = "NotificationRequestItem")]
    item: Item,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    psp_reference: String,
    #[serde(default)]
    original_reference: String,
    merchant_account_code: String,
    #[serde(default)]
    merchant_reference: String,
    amount: Amount,
    event_code: String,
    success: String,
    #[serde(default)]
    additional_data: AdditionalData,
}

#[derive(Deserialize)]
struct Amount {
    value: i64,
    currency: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdditionalData {
    hmac_signature: Option<String>,
    #[serde(rename = "recurring.shopperReference")]
    shopper_reference: Option<String>,
}

impl Item {
    fn signed_text(&self) -> String {
        [
            self.psp_reference.as_str(),
            &self.original_reference,
            &self.merchant_account_code,
            &self.merchant_reference,
            &self.amount.value.to_string(),
            &self.amount.currency,
            &self.event_code,
            &self.success,
        ]
        .join(":")
    }

    fn verify(&self, key: &[u8]) -> Result<(), PaymentError> {
        let signature = self
            .additional_data
            .hmac_signature
            .as_deref()
            .and_then(base64::decode)
            .ok_or(PaymentError::InvalidSignature)?;
        verify_hmac(key, self.signed_text().as_bytes(), &signature)
    }

    fn event(&self) -> Result<ProviderEvent, PaymentError> {
        let amount = money(self.amount.value, &self.amount.currency)?;
        let succeeded = self.success == "true";
        let (id, status) = match self.event_code.as_str() {
            "AUTHORISATION" if succeeded => {
                (&self.psp_reference, PaymentState::Succeeded)
            }
            "AUTHORISATION" => (&self.psp_reference, PaymentState::Failed),
            "CANCELLATION" if succeeded => {
                (&self.original_reference, PaymentState::Canceled)
            }
            "REFUND" if succeeded => {
                return Ok(ProviderEvent::Refunded {
                    payment: PaymentId::new(self.original_reference.as_str()),
                    amount,
                });
            }
            kind => {
                return Ok(ProviderEvent::Ignored {
                    kind: kind.to_owned(),
                });
            }
        };
        Ok(ProviderEvent::Payment(PaymentRecord {
            id: PaymentId::new(id.as_str()),
            reference: self.merchant_reference.parse().ok(),
            customer: self
                .additional_data
                .shopper_reference
                .as_deref()
                .map(CustomerId::new),
            subscription: None,
            amount,
            status,
            created_at: None,
        }))
    }
}

impl Adyen {
    /// Every item is verified before any is read.
    pub(super) fn receive(&self, body: &[u8]) -> Result<Notification, PaymentError> {
        let key = self
            .hmac_key
            .as_ref()
            .and_then(|key| hex::decode(key.expose_secret()).ok())
            .ok_or_else(|| {
                PaymentError::Config("notifications are not configured".to_owned())
            })?;
        let body: Body =
            serde_json::from_slice(body).map_err(|_| PaymentError::InvalidSignature)?;
        let mut events = Vec::with_capacity(body.notification_items.len());
        for wrapper in &body.notification_items {
            wrapper.item.verify(&key)?;
            events.push(wrapper.item.event()?);
        }
        let first = body
            .notification_items
            .first()
            .ok_or(PaymentError::InvalidSignature)?;
        let id = EventId::new(format!(
            "{}_{}_{}",
            first.item.psp_reference, first.item.event_code, first.item.success
        ));
        Ok(Notification { id, events })
    }
}

test_utils::tests_file!("_tests/test_notifications.rs");
