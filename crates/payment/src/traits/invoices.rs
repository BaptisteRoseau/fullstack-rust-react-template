use async_trait::async_trait;

use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, InvoiceId};
use crate::types::{Invoice, NewInvoice, Page};

#[async_trait]
pub trait Invoices: Send + Sync {
    async fn create_invoice(
        &self,
        invoice: &NewInvoice,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError>;

    async fn finalize_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError>;

    async fn get_invoice(&self, id: &InvoiceId) -> Result<Invoice, PaymentError>;

    async fn list_invoices(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<Vec<Invoice>, PaymentError>;

    async fn void_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError>;

    async fn download_invoice_pdf(&self, id: &InvoiceId)
    -> Result<Vec<u8>, PaymentError>;
}
