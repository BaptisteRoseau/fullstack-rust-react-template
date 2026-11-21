use payment::types::{CardBrand, SavedCard, SetupSession};
use serde::Serialize;
use utoipa::{ToResponse, ToSchema};

/// What the browser needs to finish entering a card with the payment provider.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostCardSetupResponse {
    /// Short-lived secret to hand to the provider's script. It is not a card.
    pub client_secret: String,
}

impl From<SetupSession> for PostCardSetupResponse {
    fn from(session: SetupSession) -> Self {
        Self {
            client_secret: session.client_secret.expose().to_owned(),
        }
    }
}

/// A saved card. The number and the security code are never stored here.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetCardResponse {
    pub id: String,
    /// `visa`, `mastercard`, `amex`, `discover` or `other`.
    pub brand: String,
    pub last4: String,
    pub expiry_month: u8,
    pub expiry_year: u16,
    pub is_default: bool,
}

impl From<SavedCard> for GetCardResponse {
    fn from(card: SavedCard) -> Self {
        let brand = match card.brand {
            CardBrand::Visa => "visa",
            CardBrand::Mastercard => "mastercard",
            CardBrand::Amex => "amex",
            CardBrand::Discover => "discover",
            _ => "other",
        };
        Self {
            id: card.id.to_string(),
            brand: brand.to_owned(),
            last4: card.last4,
            expiry_month: card.expiry_month,
            expiry_year: card.expiry_year,
            is_default: card.is_default,
        }
    }
}
