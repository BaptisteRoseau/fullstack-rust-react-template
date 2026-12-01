use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;
use uuid::Uuid;

use super::client::{Envelope, Paddle};
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{chargeable_minor_units, money, read_json, segment};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
    PaymentState, RawNotification,
};
use crate::types::{CardBrand, Page, SavedCard};

#[derive(Deserialize)]
pub(super) struct Transaction {
    id: String,
    status: String,
    customer_id: Option<String>,
    subscription_id: Option<String>,
    custom_data: Option<Value>,
    currency_code: String,
    details: Details,
    checkout: Option<TransactionCheckout>,
    created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    adjustments: Vec<Adjustment>,
}

#[derive(Deserialize)]
struct Details {
    totals: Totals,
    #[serde(default)]
    line_items: Vec<LineItem>,
}

#[derive(Deserialize)]
pub(super) struct Totals {
    pub grand_total: Option<String>,
    pub total: String,
}

#[derive(Deserialize)]
struct LineItem {
    id: String,
}

#[derive(Deserialize)]
struct TransactionCheckout {
    url: Option<Url>,
}

#[derive(Deserialize)]
struct Adjustment {
    action: String,
    status: String,
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct PaymentMethodData {
    id: String,
    card: Option<Card>,
}

#[derive(Deserialize)]
struct Card {
    #[serde(rename = "type")]
    brand: String,
    last4: String,
    expiry_month: u8,
    expiry_year: u16,
}

pub(super) fn amount_of(text: &str, currency: &str) -> Result<Money, PaymentError> {
    let minor_units = text
        .parse()
        .map_err(|_| PaymentError::Provider("unreadable amount".to_owned()))?;
    money(minor_units, currency)
}

pub(super) fn reference_of(custom_data: Option<&Value>) -> Option<Uuid> {
    custom_data?.get("reference")?.as_str()?.parse().ok()
}

pub(super) fn to_record(
    transaction: &Transaction,
) -> Result<PaymentRecord, PaymentError> {
    let refunded = transaction.adjustments.iter().any(|adjustment| {
        adjustment.action == "refund"
            && adjustment.status == "approved"
            && adjustment.kind.as_deref() == Some("full")
    });
    let status = match transaction.status.as_str() {
        _ if refunded => PaymentState::Refunded,
        "paid" | "completed" => PaymentState::Succeeded,
        "canceled" => PaymentState::Canceled,
        "past_due" => PaymentState::Failed,
        _ => PaymentState::Pending,
    };
    let totals = &transaction.details.totals;
    Ok(PaymentRecord {
        id: PaymentId::new(transaction.id.as_str()),
        reference: reference_of(transaction.custom_data.as_ref()),
        customer: transaction.customer_id.as_deref().map(CustomerId::new),
        subscription: transaction
            .subscription_id
            .as_deref()
            .map(SubscriptionId::new),
        amount: amount_of(
            totals.grand_total.as_deref().unwrap_or(&totals.total),
            &transaction.currency_code,
        )?,
        status,
        created_at: transaction.created_at,
    })
}

fn to_card(method: PaymentMethodData) -> Option<SavedCard> {
    let card = method.card?;
    Some(SavedCard {
        id: PaymentMethodId::new(method.id),
        brand: match card.brand.as_str() {
            "visa" => CardBrand::Visa,
            "mastercard" => CardBrand::Mastercard,
            "american_express" => CardBrand::Amex,
            "discover" => CardBrand::Discover,
            _ => CardBrand::Other,
        },
        last4: card.last4,
        expiry_month: card.expiry_month,
        expiry_year: card.expiry_year,
    })
}

impl Paddle {
    async fn read_transaction(
        &self,
        id: &PaymentId,
    ) -> Result<Transaction, PaymentError> {
        let path = format!("transactions/{}?include=adjustments", segment(id.as_str())?);
        self.get(&path).await
    }
}

#[async_trait]
impl PaymentProvider for Paddle {
    fn name(&self) -> &'static str {
        "paddle"
    }

    /// The page is the "default payment link" set in the Paddle dashboard, a page of the
    /// application that loads Paddle's script. The return URL is set there, not here.
    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let billing_cycle = match request.billing {
            Billing::Once => Value::Null,
            Billing::Monthly => json!({"interval": "month", "frequency": 1}),
        };
        let mut body = json!({
            "items": [{
                "quantity": 1,
                "price": {
                    "description": request.description,
                    "unit_price": {
                        "amount": minor_units.to_string(),
                        "currency_code": request.amount.currency().iso_alpha_code,
                    },
                    "billing_cycle": billing_cycle,
                    "product": {
                        "name": request.description,
                        "tax_category": self.tax_category,
                    },
                },
            }],
            "custom_data": {"reference": request.reference},
        });
        if let Some(customer) = &request.buyer.customer {
            body["customer_id"] = customer.as_str().into();
        }
        let transaction: Transaction = self.post("transactions", body).await?;
        let url = transaction
            .checkout
            .and_then(|checkout| checkout.url)
            .ok_or_else(|| {
                PaymentError::Config("no default payment link is set".to_owned())
            })?;
        Ok(Checkout {
            url,
            payment: Some(PaymentId::new(transaction.id)),
            customer: request.buyer.customer.clone(),
        })
    }

    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.receive(notification)
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<PaymentRecord, PaymentError> {
        to_record(&self.read_transaction(id).await?)
    }

    /// Paddle reviews a refund before paying it, and has no idempotency key.
    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        _reference: Uuid,
    ) -> Result<(), PaymentError> {
        let partial = amount
            .map(|amount| chargeable_minor_units(amount, self.max_minor_units))
            .transpose()?;
        let mut body = json!({
            "action": "refund",
            "transaction_id": segment(id.as_str())?,
            "reason": "Requested by the merchant",
            "type": "full",
        });
        if let Some(minor_units) = partial {
            let transaction = self.read_transaction(id).await?;
            let item = transaction.details.line_items.first().ok_or_else(|| {
                PaymentError::InvalidState("the payment has no line".to_owned())
            })?;
            body["type"] = "partial".into();
            body["items"] = json!([{
                "item_id": item.id,
                "type": "partial",
                "amount": minor_units.to_string(),
            }]);
        }
        let _: Value = self.post("adjustments", body).await?;
        Ok(())
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let path = format!("subscriptions/{}/cancel", segment(id.as_str())?);
        let _: Value = self
            .post(&path, json!({"effective_from": "next_billing_period"}))
            .await?;
        Ok(())
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let path = format!("customers/{}/payment-methods", segment(customer.as_str())?);
        let methods: Vec<PaymentMethodData> = self.get(&path).await?;
        Ok(methods.into_iter().filter_map(to_card).collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        let path = format!(
            "customers/{}/payment-methods/{}",
            segment(customer.as_str())?,
            segment(card.as_str())?
        );
        let _: Value = read_json(self.request(Method::DELETE, &path)).await?;
        Ok(())
    }

    async fn list_payments(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<PaymentPage, PaymentError> {
        let mut request = self.request(Method::GET, "transactions").query(&[
            ("customer_id", segment(customer.as_str())?),
            ("per_page", &page.limit.to_string()),
        ]);
        if let Some(after) = &page.starting_after {
            request = request.query(&[("after", segment(after)?)]);
        }
        let found: Envelope<Vec<Transaction>> = read_json(request).await?;
        let payments = found
            .data
            .iter()
            .map(to_record)
            .collect::<Result<Vec<_>, _>>()?;
        let has_more = found
            .meta
            .and_then(|meta| meta.pagination)
            .is_some_and(|pagination| pagination.has_more);
        let next = payments
            .last()
            .filter(|_| has_more)
            .map(|payment| payment.id.to_string());
        Ok(PaymentPage { payments, next })
    }
}
