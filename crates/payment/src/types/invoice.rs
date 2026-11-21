use chrono::{DateTime, Utc};
use url::Url;

use super::Metadata;
use crate::ids::{CustomerId, InvoiceId};
use crate::money::Money;

#[derive(Debug, Clone)]
pub struct Invoice {
    pub id: InvoiceId,
    pub customer: CustomerId,
    pub status: InvoiceStatus,
    pub total: Money,
    pub amount_due: Money,
    pub lines: Vec<InvoiceLine>,
    pub hosted_url: Option<Url>,
    pub pdf_url: Option<Url>,
    pub issued_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct InvoiceLine {
    pub description: String,
    pub amount: Money,
    pub quantity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvoiceStatus {
    Draft,
    Open,
    Paid,
    Void,
    Uncollectible,
}

#[derive(Debug, Clone)]
pub struct NewInvoice {
    pub customer: CustomerId,
    pub lines: Vec<NewInvoiceLine>,
    pub due_in_days: Option<u32>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone)]
pub struct NewInvoiceLine {
    pub description: String,
    pub amount: Money,
    pub quantity: u32,
}
