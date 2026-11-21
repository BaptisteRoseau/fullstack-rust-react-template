use async_trait::async_trait;
use stripe::StripeRequest;
use stripe_billing::invoice::{
    CreateInvoice, FinalizeInvoiceInvoice, ListInvoice, RetrieveInvoice,
    VoidInvoiceInvoice,
};
use stripe_billing::invoice_item::CreateInvoiceItem;
use url::Url;

use super::client::{Stripe, strategy, strategy_for};
use super::mapping::{
    chargeable_minor_units, currency_to_stripe, map_error, metadata_to_stripe,
    money_from_stripe, timestamp,
};
use crate::error::PaymentError;
use crate::ids::{CustomerId, IdempotencyKey, InvoiceId};
use crate::traits::Invoices;
use crate::types::{Invoice, InvoiceLine, InvoiceStatus, NewInvoice, Page};

const MAX_PDF_BYTES: usize = 10 * 1024 * 1024;
const STRIPE_HOST_SUFFIX: &str = ".stripe.com";

fn invoice_status(
    status: Option<&stripe_shared::InvoiceStatus>,
) -> Result<InvoiceStatus, PaymentError> {
    use stripe_shared::InvoiceStatus as Remote;
    match status {
        Some(Remote::Draft) => Ok(InvoiceStatus::Draft),
        Some(Remote::Open) => Ok(InvoiceStatus::Open),
        Some(Remote::Paid) => Ok(InvoiceStatus::Paid),
        Some(Remote::Void) => Ok(InvoiceStatus::Void),
        Some(Remote::Uncollectible) => Ok(InvoiceStatus::Uncollectible),
        _ => Err(PaymentError::Provider("unknown invoice status".to_owned())),
    }
}

fn parse_url(value: Option<String>) -> Option<Url> {
    value.and_then(|text| Url::parse(&text).ok())
}

fn to_invoice(invoice: stripe_shared::Invoice) -> Result<Invoice, PaymentError> {
    let id = invoice
        .id
        .ok_or_else(|| PaymentError::Provider("the invoice has no id".to_owned()))?;
    let customer = invoice.customer.ok_or_else(|| {
        PaymentError::Provider("the invoice has no customer".to_owned())
    })?;
    let lines = invoice
        .lines
        .data
        .iter()
        .map(|line| {
            Ok(InvoiceLine {
                description: line.description.clone().unwrap_or_default(),
                amount: money_from_stripe(line.amount, &invoice.currency)?,
                quantity: line
                    .quantity
                    .and_then(|quantity| u32::try_from(quantity).ok())
                    .unwrap_or(1),
            })
        })
        .collect::<Result<Vec<_>, PaymentError>>()?;
    Ok(Invoice {
        id: InvoiceId::new(id.as_str()),
        customer: CustomerId::new(customer.id().as_str()),
        status: invoice_status(invoice.status.as_ref())?,
        total: money_from_stripe(invoice.total, &invoice.currency)?,
        amount_due: money_from_stripe(invoice.amount_due, &invoice.currency)?,
        lines,
        hosted_url: parse_url(invoice.hosted_invoice_url),
        pdf_url: parse_url(invoice.invoice_pdf),
        issued_at: invoice.status_transitions.finalized_at.map(timestamp),
    })
}

fn is_stripe_pdf_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| host.ends_with(STRIPE_HOST_SUFFIX))
}

#[async_trait]
impl Invoices for Stripe {
    async fn create_invoice(
        &self,
        invoice: &NewInvoice,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        let Some(first_line) = invoice.lines.first() else {
            return Err(PaymentError::InvalidState(
                "an invoice needs at least one line".to_owned(),
            ));
        };
        let currency = first_line.amount.currency();
        if invoice
            .lines
            .iter()
            .any(|line| line.amount.currency() != currency)
        {
            return Err(PaymentError::InvalidState(
                "every line must use one currency".to_owned(),
            ));
        }
        let mut unit_amounts = Vec::with_capacity(invoice.lines.len());
        for line in &invoice.lines {
            unit_amounts
                .push(chargeable_minor_units(&line.amount, self.max_minor_units)?);
        }
        let stripe_currency = currency_to_stripe(currency)?;

        let mut builder = CreateInvoice::new()
            .customer(invoice.customer.as_str())
            .currency(stripe_currency.clone())
            .auto_advance(false);
        if let Some(metadata) = metadata_to_stripe(&invoice.metadata) {
            builder = builder.metadata(metadata);
        }
        if let Some(days) = invoice.due_in_days {
            builder = builder
                .collection_method(stripe_shared::InvoiceCollectionMethod::SendInvoice)
                .days_until_due(days);
        }
        let draft = builder
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        let draft_id = draft
            .id
            .as_ref()
            .ok_or_else(|| PaymentError::Provider("the invoice has no id".to_owned()))?
            .as_str()
            .to_owned();

        for (index, (line, unit_amount)) in
            invoice.lines.iter().zip(unit_amounts).enumerate()
        {
            CreateInvoiceItem::new()
                .customer(invoice.customer.as_str())
                .invoice(&draft_id)
                .currency(stripe_currency.clone())
                .description(&line.description)
                .quantity(u64::from(line.quantity))
                .unit_amount_decimal(unit_amount.to_string())
                .customize()
                .request_strategy(strategy_for(&format!("{}:line{index}", key.as_str()))?)
                .send(&self.client)
                .await
                .map_err(map_error)?;
        }
        self.get_invoice(&InvoiceId::new(draft_id)).await
    }

    async fn finalize_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        let invoice = FinalizeInvoiceInvoice::new(id.as_str())
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_invoice(invoice)
    }

    async fn get_invoice(&self, id: &InvoiceId) -> Result<Invoice, PaymentError> {
        let invoice = RetrieveInvoice::new(id.as_str())
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_invoice(invoice)
    }

    async fn list_invoices(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<Vec<Invoice>, PaymentError> {
        let mut builder = ListInvoice::new()
            .customer(customer.as_str())
            .limit(i64::from(page.limit));
        if let Some(cursor) = &page.starting_after {
            builder = builder.starting_after(cursor);
        }
        let invoices = builder.send(&self.client).await.map_err(map_error)?;
        invoices.data.into_iter().map(to_invoice).collect()
    }

    async fn void_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        let invoice = VoidInvoiceInvoice::new(id.as_str())
            .customize()
            .request_strategy(strategy(key)?)
            .send(&self.client)
            .await
            .map_err(map_error)?;
        to_invoice(invoice)
    }

    async fn download_invoice_pdf(
        &self,
        id: &InvoiceId,
    ) -> Result<Vec<u8>, PaymentError> {
        let invoice = self.get_invoice(id).await?;
        let url = invoice.pdf_url.filter(is_stripe_pdf_url).ok_or_else(|| {
            PaymentError::InvalidState("the invoice has no PDF yet".to_owned())
        })?;
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|_| PaymentError::Unavailable)?;
        if !response.status().is_success() {
            return Err(PaymentError::Provider(
                "the invoice PDF could not be fetched".to_owned(),
            ));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|_| PaymentError::Unavailable)?;
        if bytes.len() > MAX_PDF_BYTES {
            return Err(PaymentError::Provider(
                "the invoice PDF is too large".to_owned(),
            ));
        }
        Ok(bytes.to_vec())
    }
}

test_utils::tests_file!("_tests/test_invoices.rs");
