use crate::ids::PaymentMethodId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CardBrand {
    Visa,
    Mastercard,
    Amex,
    Discover,
    Other,
}

/// Display data of a stored card. The full number and the CVC are never held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedCard {
    pub id: PaymentMethodId,
    pub brand: CardBrand,
    pub last4: String,
    pub expiry_month: u8,
    pub expiry_year: u16,
}
