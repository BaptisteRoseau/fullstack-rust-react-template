use async_trait::async_trait;
use chrono::NaiveDate;
use chrono::{DateTime, Datelike, Utc};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;
use uuid::Uuid;

use super::client::Mollie;
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{
    chargeable_minor_units, composite_subscription, from_decimal, read_json, segment,
    split_subscription, to_decimal,
};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
    PaymentState, RawNotification,
};
use crate::types::{CardBrand, Page, SavedCard};

const IDEMPOTENCY_HEADER: &str = "Idempotency-Key";

#[derive(Deserialize)]
pub(super) struct Amount {
    pub value: String,
    pub currency: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RemotePayment {
    pub id: String,
    pub status: String,
    pub amount: Amount,
    pub amount_refunded: Option<Amount>,
    pub amount_remaining: Option<Amount>,
    pub customer_id: Option<String>,
    pub subscription_id: Option<String>,
    pub sequence_type: Option<String>,
    pub metadata: Option<Value>,
    pub created_at: Option<DateTime<Utc>>,
    pub paid_at: Option<DateTime<Utc>>,
    #[serde(rename = "_links")]
    links: Option<Links>,
}

#[derive(Deserialize)]
struct Links {
    checkout: Option<Link>,
    next: Option<Link>,
}

#[derive(Deserialize)]
struct Link {
    href: Url,
}

#[derive(Deserialize)]
struct Created {
    id: String,
}

#[derive(Deserialize)]
struct List<T> {
    #[serde(rename = "_embedded")]
    embedded: T,
    #[serde(rename = "_links")]
    links: Option<Links>,
}

#[derive(Deserialize)]
struct Payments {
    payments: Vec<RemotePayment>,
}

#[derive(Deserialize)]
struct Mandates {
    mandates: Vec<Mandate>,
}

#[derive(Deserialize)]
struct Mandate {
    id: String,
    method: String,
    status: String,
    details: Option<MandateDetails>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MandateDetails {
    card_number: Option<String>,
    card_label: Option<String>,
    card_expiry_date: Option<NaiveDate>,
}

pub(super) fn to_record(payment: &RemotePayment) -> Result<PaymentRecord, PaymentError> {
    let amount = from_decimal(&payment.amount.value, &payment.amount.currency)?;
    let status = match payment.status.as_str() {
        "paid" if payment.fully_refunded() => PaymentState::Refunded,
        "paid" => PaymentState::Succeeded,
        "failed" | "expired" => PaymentState::Failed,
        "canceled" => PaymentState::Canceled,
        _ => PaymentState::Pending,
    };
    let subscription = payment
        .customer_id
        .as_deref()
        .zip(payment.subscription_id.as_deref())
        .map(|(customer, id)| composite_subscription(customer, id));
    Ok(PaymentRecord {
        id: PaymentId::new(payment.id.as_str()),
        reference: reference_of(payment.metadata.as_ref()),
        customer: payment.customer_id.as_deref().map(CustomerId::new),
        subscription,
        amount,
        status,
        created_at: payment.created_at,
    })
}

pub(super) fn reference_of(metadata: Option<&Value>) -> Option<Uuid> {
    metadata?.get("reference")?.as_str()?.parse().ok()
}

impl RemotePayment {
    fn fully_refunded(&self) -> bool {
        self.amount_refunded
            .as_ref()
            .is_some_and(|refunded| refunded.value == self.amount.value)
    }
}

fn to_card(mandate: Mandate) -> Option<SavedCard> {
    if mandate.method != "creditcard" || mandate.status != "valid" {
        return None;
    }
    let details = mandate.details?;
    let expiry = details.card_expiry_date?;
    Some(SavedCard {
        id: PaymentMethodId::new(mandate.id),
        brand: match details.card_label.as_deref() {
            Some("Visa") => CardBrand::Visa,
            Some("Mastercard") => CardBrand::Mastercard,
            Some("American Express") => CardBrand::Amex,
            _ => CardBrand::Other,
        },
        last4: details.card_number?,
        expiry_month: u8::try_from(expiry.month()).ok()?,
        expiry_year: u16::try_from(expiry.year()).ok()?,
    })
}

impl Mollie {
    pub(super) async fn read_payment(
        &self,
        id: &str,
    ) -> Result<RemotePayment, PaymentError> {
        let path = format!("payments/{}", segment(id)?);
        read_json(self.request(Method::GET, &path)).await
    }

    async fn customer_for(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CustomerId, PaymentError> {
        if let Some(customer) = &request.buyer.customer {
            return Ok(customer.clone());
        }
        let created: Created = read_json(
            self.request(Method::POST, "customers")
                .header(
                    IDEMPOTENCY_HEADER,
                    format!("customer-{}", request.buyer.reference),
                )
                .json_body(&json!({"email": request.buyer.email})),
        )
        .await?;
        Ok(CustomerId::new(created.id))
    }
}

/// `reqwest` is built without its `json` feature.
pub(super) trait JsonBody {
    fn json_body(self, body: &Value) -> Self;
}

impl JsonBody for reqwest::RequestBuilder {
    fn json_body(self, body: &Value) -> Self {
        self.header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
    }
}

#[async_trait]
impl PaymentProvider for Mollie {
    fn name(&self) -> &'static str {
        "mollie"
    }

    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let customer = self.customer_for(request).await?;
        let (sequence, billing) = match request.billing {
            Billing::Once => ("oneoff", "once"),
            Billing::Monthly => ("first", "monthly"),
        };
        let body = json!({
            "amount": {
                "value": to_decimal(minor_units, &request.amount),
                "currency": request.amount.currency().iso_alpha_code,
            },
            "description": request.description,
            "redirectUrl": request.return_url,
            "webhookUrl": self.notification_url,
            "customerId": customer.as_str(),
            "sequenceType": sequence,
            "metadata": {"reference": request.reference, "billing": billing},
        });
        let payment: RemotePayment = read_json(
            self.request(Method::POST, "payments")
                .header(IDEMPOTENCY_HEADER, request.reference.to_string())
                .json_body(&body),
        )
        .await?;
        let url = payment
            .links
            .and_then(|links| links.checkout)
            .ok_or_else(|| {
                PaymentError::Provider("the payment has no checkout page".to_owned())
            })?;
        Ok(Checkout {
            url: url.href,
            payment: Some(PaymentId::new(payment.id)),
            customer: Some(customer),
        })
    }

    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.receive(notification.body).await
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<PaymentRecord, PaymentError> {
        to_record(&self.read_payment(id.as_str()).await?)
    }

    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        reference: Uuid,
    ) -> Result<(), PaymentError> {
        let requested = amount
            .map(|amount| {
                let minor_units = chargeable_minor_units(amount, self.max_minor_units)?;
                Ok::<_, PaymentError>(json!({
                    "value": to_decimal(minor_units, amount),
                    "currency": amount.currency().iso_alpha_code,
                }))
            })
            .transpose()?;
        let value = match requested {
            Some(value) => value,
            None => {
                let remaining = self
                    .read_payment(id.as_str())
                    .await?
                    .amount_remaining
                    .ok_or_else(|| {
                        PaymentError::InvalidState("nothing to refund".to_owned())
                    })?;
                json!({"value": remaining.value, "currency": remaining.currency})
            }
        };
        let path = format!("payments/{}/refunds", segment(id.as_str())?);
        let _: Value = read_json(
            self.request(Method::POST, &path)
                .header(IDEMPOTENCY_HEADER, reference.to_string())
                .json_body(&json!({"amount": value, "description": "Refund"})),
        )
        .await?;
        Ok(())
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let (customer, subscription) = split_subscription(id)?;
        let path = format!("customers/{customer}/subscriptions/{subscription}");
        let _: Value = read_json(self.request(Method::DELETE, &path)).await?;
        Ok(())
    }

    /// A saved card is a mandate here.
    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let path = format!("customers/{}/mandates", segment(customer.as_str())?);
        let list: List<Mandates> = read_json(self.request(Method::GET, &path)).await?;
        Ok(list
            .embedded
            .mandates
            .into_iter()
            .filter_map(to_card)
            .collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        let path = format!(
            "customers/{}/mandates/{}",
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
        let path = format!("customers/{}/payments", segment(customer.as_str())?);
        let mut request = self
            .request(Method::GET, &path)
            .query(&[("limit", page.limit.to_string())]);
        if let Some(from) = &page.starting_after {
            request = request.query(&[("from", segment(from)?)]);
        }
        let list: List<Payments> = read_json(request).await?;
        let next = list.links.and_then(|links| links.next).and_then(|link| {
            link.href
                .query_pairs()
                .find(|(key, _)| key == "from")
                .map(|(_, value)| value.into_owned())
        });
        let payments = list
            .embedded
            .payments
            .iter()
            .map(to_record)
            .collect::<Result<_, _>>()?;
        Ok(PaymentPage { payments, next })
    }
}
