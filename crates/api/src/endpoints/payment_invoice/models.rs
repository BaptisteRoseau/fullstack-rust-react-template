use chrono::{DateTime, Utc};
use payment::money::Money;
use payment::types::{Invoice, InvoiceLine, InvoiceStatus};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToResponse, ToSchema};

/// An amount of money. The amount is a decimal string, so no client rounds it as a float.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MoneyResponse {
    /// For example `"12.34"`.
    pub amount: String,
    /// ISO 4217 code, for example `"EUR"`.
    pub currency: String,
}

impl From<Money> for MoneyResponse {
    fn from(money: Money) -> Self {
        Self {
            amount: money.amount().to_string(),
            currency: money.currency().iso_alpha_code.to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InvoiceLineResponse {
    pub description: String,
    pub amount: MoneyResponse,
    pub quantity: u32,
}

impl From<InvoiceLine> for InvoiceLineResponse {
    fn from(line: InvoiceLine) -> Self {
        Self {
            description: line.description,
            amount: line.amount.into(),
            quantity: line.quantity,
        }
    }
}

/// An invoice of the logged in user.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetInvoiceResponse {
    pub id: String,
    /// `draft`, `open`, `paid`, `void`, `uncollectible` or `other`.
    pub status: String,
    pub total: MoneyResponse,
    pub amount_due: MoneyResponse,
    pub lines: Vec<InvoiceLineResponse>,
    /// Page of the payment provider where the invoice can be read and paid.
    pub hosted_url: Option<String>,
    pub issued_at: Option<DateTime<Utc>>,
}

impl From<Invoice> for GetInvoiceResponse {
    fn from(invoice: Invoice) -> Self {
        let status = match invoice.status {
            InvoiceStatus::Draft => "draft",
            InvoiceStatus::Open => "open",
            InvoiceStatus::Paid => "paid",
            InvoiceStatus::Void => "void",
            InvoiceStatus::Uncollectible => "uncollectible",
            _ => "other",
        };
        Self {
            id: invoice.id.to_string(),
            status: status.to_owned(),
            total: invoice.total.into(),
            amount_due: invoice.amount_due.into(),
            lines: invoice.lines.into_iter().map(Into::into).collect(),
            hosted_url: invoice.hosted_url.map(|url| url.to_string()),
            issued_at: invoice.issued_at,
        }
    }
}

/// Paging of the invoice list.
#[derive(Debug, Deserialize, ToSchema, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetInvoicesParams {
    /// How many invoices to return, from 1 to 100. Defaults to 10.
    pub limit: Option<u8>,
    /// The id of the last invoice of the previous page.
    pub starting_after: Option<String>,
}
