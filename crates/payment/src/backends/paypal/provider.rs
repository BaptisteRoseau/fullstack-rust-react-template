use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use url::Url;
use uuid::Uuid;

use super::client::PayPal;
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{
    chargeable_minor_units, from_decimal, read_json, segment, to_decimal,
};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
    PaymentState, RawNotification,
};
use crate::types::{CardBrand, Page, SavedCard};

#[derive(Deserialize)]
pub(super) struct Link {
    pub rel: String,
    pub href: Url,
}

#[derive(Deserialize)]
struct Created {
    #[serde(default)]
    links: Vec<Link>,
}

#[derive(Deserialize)]
pub(super) struct Amount {
    pub currency_code: String,
    pub value: String,
}

#[derive(Deserialize)]
pub(super) struct Capture {
    pub id: String,
    pub status: String,
    pub amount: Amount,
    pub custom_id: Option<String>,
    pub create_time: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
struct Vault {
    #[serde(default)]
    payment_tokens: Vec<Token>,
}

#[derive(Deserialize)]
struct Token {
    id: String,
    payment_source: Source,
}

#[derive(Deserialize)]
struct Source {
    card: Option<Card>,
}

#[derive(Deserialize)]
struct Card {
    brand: Option<String>,
    last_digits: Option<String>,
    expiry: Option<String>,
}

pub(super) fn to_record(capture: Capture) -> Result<PaymentRecord, PaymentError> {
    let status = match capture.status.as_str() {
        "COMPLETED" | "PARTIALLY_REFUNDED" => PaymentState::Succeeded,
        "REFUNDED" => PaymentState::Refunded,
        "DECLINED" | "FAILED" => PaymentState::Failed,
        _ => PaymentState::Pending,
    };
    Ok(PaymentRecord {
        amount: from_decimal(&capture.amount.value, &capture.amount.currency_code)?,
        reference: capture.custom_id.and_then(|id| id.parse().ok()),
        id: PaymentId::new(capture.id),
        customer: None,
        subscription: None,
        status,
        created_at: capture.create_time,
    })
}

fn to_card(token: Token) -> Option<SavedCard> {
    let card = token.payment_source.card?;
    let expiry = card.expiry?;
    let (year, month) = expiry.split_once('-')?;
    Some(SavedCard {
        id: PaymentMethodId::new(token.id),
        brand: match card.brand.as_deref() {
            Some("VISA") => CardBrand::Visa,
            Some("MASTERCARD") => CardBrand::Mastercard,
            Some("AMEX") => CardBrand::Amex,
            Some("DISCOVER") => CardBrand::Discover,
            _ => CardBrand::Other,
        },
        last4: card.last_digits?,
        expiry_month: month.parse().ok()?,
        expiry_year: year.parse().ok()?,
    })
}

fn approval_url(links: Vec<Link>) -> Result<Url, PaymentError> {
    links
        .into_iter()
        .find(|link| matches!(link.rel.as_str(), "payer-action" | "approve"))
        .map(|link| link.href)
        .ok_or_else(|| {
            PaymentError::Provider("the checkout has no approval page".to_owned())
        })
}

fn amount_json(minor_units: i64, amount: &Money) -> Value {
    json!({
        "currency_code": amount.currency().iso_alpha_code,
        "value": to_decimal(minor_units, amount),
    })
}

#[async_trait]
impl PaymentProvider for PayPal {
    fn name(&self) -> &'static str {
        "paypal"
    }

    /// The payment is only taken once the approval notification is handled.
    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let price = amount_json(minor_units, &request.amount);
        let pages = json!({
            "return_url": request.return_url,
            "cancel_url": request.return_url,
        });
        let (path, body) = match request.billing {
            Billing::Once => (
                "v2/checkout/orders",
                json!({
                    "intent": "CAPTURE",
                    "purchase_units": [{
                        "custom_id": request.reference,
                        "description": request.description,
                        "amount": price,
                    }],
                    "payment_source": {"paypal": {"experience_context": pages}},
                }),
            ),
            Billing::Monthly => {
                let plan = self.monthly_plan_id.as_deref().ok_or_else(|| {
                    PaymentError::Config("no monthly plan is configured".to_owned())
                })?;
                (
                    "v1/billing/subscriptions",
                    json!({
                        "plan_id": plan,
                        "custom_id": request.reference,
                        "subscriber": {"email_address": request.buyer.email},
                        "plan": {"billing_cycles": [{
                            "sequence": 1,
                            "pricing_scheme": {"fixed_price": price},
                        }]},
                        "application_context": pages,
                    }),
                )
            }
        };
        let created: Created = self
            .post_json(path, Some(request.reference.to_string()), body)
            .await?;
        Ok(Checkout {
            url: approval_url(created.links)?,
            payment: None,
            customer: request.buyer.customer.clone(),
        })
    }

    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.receive(notification).await
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<PaymentRecord, PaymentError> {
        let path = format!("v2/payments/captures/{}", segment(id.as_str())?);
        to_record(self.get(&path).await?)
    }

    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        reference: Uuid,
    ) -> Result<(), PaymentError> {
        let mut body = Map::new();
        if let Some(amount) = amount {
            let minor_units = chargeable_minor_units(amount, self.max_minor_units)?;
            body.insert("amount".to_owned(), amount_json(minor_units, amount));
        }
        let path = format!("v2/payments/captures/{}/refund", segment(id.as_str())?);
        let _: Value = self
            .post_json(&path, Some(reference.to_string()), Value::Object(body))
            .await?;
        Ok(())
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let path = format!("v1/billing/subscriptions/{}/cancel", segment(id.as_str())?);
        let _: Value = self
            .post_json(&path, None, json!({"reason": "Requested by the customer"}))
            .await?;
        Ok(())
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let request = self
            .request(Method::GET, "v3/vault/payment-tokens")
            .await?
            .query(&[("customer_id", segment(customer.as_str())?)]);
        let vault: Vault = read_json(request).await?;
        Ok(vault
            .payment_tokens
            .into_iter()
            .filter_map(to_card)
            .collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        let path = format!("v3/vault/payment-tokens/{}", segment(card.as_str())?);
        let cards = self.list_cards(customer).await?;
        if !cards.iter().any(|saved| &saved.id == card) {
            return Err(PaymentError::NotFound(format!("card {card}")));
        }
        let _: Value = read_json(self.request(Method::DELETE, &path).await?).await?;
        Ok(())
    }

    /// PayPal's transaction search covers 31 days and cannot filter by customer.
    async fn list_payments(
        &self,
        _customer: &CustomerId,
        _page: &Page,
    ) -> Result<PaymentPage, PaymentError> {
        Err(PaymentError::Unsupported(
            "payments cannot be listed by customer",
        ))
    }
}
