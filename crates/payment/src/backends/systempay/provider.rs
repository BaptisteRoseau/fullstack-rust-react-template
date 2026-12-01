use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use url::Url;
use uuid::Uuid;

use super::client::SystemPay;
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{chargeable_minor_units, money, segment, split_subscription};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
    PaymentState, RawNotification,
};
use crate::types::{CardBrand, Page, SavedCard};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Transaction {
    pub uuid: String,
    pub amount: i64,
    pub currency: String,
    pub detailed_status: String,
    pub operation_type: Option<String>,
    pub creation_date: DateTime<Utc>,
    pub payment_method_token: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Deserialize)]
struct Transactions {
    transactions: Vec<Transaction>,
}

#[derive(Deserialize)]
struct PaymentOrder {
    #[serde(rename = "paymentURL")]
    payment_url: Url,
}

#[derive(Deserialize)]
struct Wallet {
    #[serde(default)]
    tokens: Vec<Token>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Token {
    payment_method_token: String,
    token_details: TokenDetails,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenDetails {
    effective_brand: Option<String>,
    pan: Option<String>,
    expiry_month: Option<u8>,
    expiry_year: Option<u16>,
}

fn payment_state(detailed_status: &str) -> PaymentState {
    match detailed_status {
        "ACCEPTED" | "AUTHORISED" | "AUTHORISED_TO_VALIDATE" | "CAPTURED" => {
            PaymentState::Succeeded
        }
        "REFUSED" | "ERROR" | "CAPTURE_FAILED" => PaymentState::Failed,
        "CANCELLED" => PaymentState::Canceled,
        _ => PaymentState::Pending,
    }
}

pub(super) fn reference_of(metadata: Option<&Value>) -> Option<Uuid> {
    metadata?.get("reference")?.as_str()?.parse().ok()
}

/// The payment id is the order id, as no transaction exists before the card is entered.
pub(super) fn to_record(
    order: PaymentId,
    customer: Option<CustomerId>,
    transaction: &Transaction,
) -> Result<PaymentRecord, PaymentError> {
    Ok(PaymentRecord {
        id: order,
        reference: reference_of(transaction.metadata.as_ref()),
        customer,
        subscription: None,
        amount: money(transaction.amount, &transaction.currency)?,
        status: payment_state(&transaction.detailed_status),
        created_at: Some(transaction.creation_date),
    })
}

fn latest_debit(transactions: Vec<Transaction>) -> Result<Transaction, PaymentError> {
    transactions
        .into_iter()
        .filter(|transaction| transaction.operation_type.as_deref() != Some("CREDIT"))
        .max_by_key(|transaction| transaction.creation_date)
        .ok_or_else(|| PaymentError::NotFound("the order has no payment".to_owned()))
}

fn to_card(token: Token) -> Option<SavedCard> {
    let details = token.token_details;
    let pan = details.pan?;
    Some(SavedCard {
        id: PaymentMethodId::new(token.payment_method_token),
        brand: match details.effective_brand.as_deref() {
            Some("VISA" | "VISA_ELECTRON") => CardBrand::Visa,
            Some("MASTERCARD" | "MAESTRO") => CardBrand::Mastercard,
            Some("AMEX") => CardBrand::Amex,
            Some("DISCOVER") => CardBrand::Discover,
            _ => CardBrand::Other,
        },
        last4: pan.get(pan.len().checked_sub(4)?..)?.to_owned(),
        expiry_month: details.expiry_month?,
        expiry_year: details.expiry_year?,
    })
}

impl SystemPay {
    async fn debit_of(&self, order: &PaymentId) -> Result<Transaction, PaymentError> {
        let found: Transactions = self
            .call("Order/Get", json!({"orderId": segment(order.as_str())?}))
            .await?;
        latest_debit(found.transactions)
    }
}

#[async_trait]
impl PaymentProvider for SystemPay {
    fn name(&self) -> &'static str {
        "systempay"
    }

    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        let customer = request.buyer.customer.clone().unwrap_or_else(|| {
            CustomerId::new(request.buyer.reference.simple().to_string())
        });
        let (action, billing) = match request.billing {
            Billing::Once => ("PAYMENT", "once"),
            Billing::Monthly => ("REGISTER_PAY", "monthly"),
        };
        let order: PaymentOrder = self
            .call(
                "Charge/CreatePaymentOrder",
                json!({
                    "amount": minor_units,
                    "currency": request.amount.currency().iso_alpha_code,
                    "orderId": request.reference,
                    "customer": {
                        "reference": customer.as_str(),
                        "email": request.buyer.email,
                    },
                    "formAction": action,
                    "channelOptions": {"channelType": "URL"},
                    "returnMode": "GET",
                    "returnUrl": request.return_url,
                    "metadata": {"reference": request.reference, "billing": billing},
                }),
            )
            .await?;
        Ok(Checkout {
            url: order.payment_url,
            payment: Some(PaymentId::new(request.reference.to_string())),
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
        let transaction = self.debit_of(id).await?;
        to_record(id.clone(), None, &transaction)
    }

    /// There is no idempotency key: a retry may refund twice.
    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        _reference: Uuid,
    ) -> Result<(), PaymentError> {
        let mut body = Map::new();
        if let Some(amount) = amount {
            let minor_units = chargeable_minor_units(amount, self.max_minor_units)?;
            body.insert("amount".to_owned(), minor_units.into());
            body.insert(
                "currency".to_owned(),
                amount.currency().iso_alpha_code.into(),
            );
        }
        body.insert("uuid".to_owned(), self.debit_of(id).await?.uuid.into());
        let _: Value = self.call("Transaction/Refund", Value::Object(body)).await?;
        Ok(())
    }

    async fn cancel_subscription(&self, id: &SubscriptionId) -> Result<(), PaymentError> {
        let (card, subscription) = split_subscription(id)?;
        let _: Value = self
            .call(
                "Subscription/Cancel",
                json!({"subscriptionId": subscription, "paymentMethodToken": card}),
            )
            .await?;
        Ok(())
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let wallet: Wallet = self
            .call(
                "CustomerWallet/Get",
                json!({
                    "customerReference": segment(customer.as_str())?,
                    "tokenStatus": "ACTIVE",
                }),
            )
            .await?;
        Ok(wallet.tokens.into_iter().filter_map(to_card).collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        segment(card.as_str())?;
        let cards = self.list_cards(customer).await?;
        if !cards.iter().any(|saved| &saved.id == card) {
            return Err(PaymentError::NotFound(format!("card {card}")));
        }
        let _: Value = self
            .call("Token/Cancel", json!({"paymentMethodToken": card.as_str()}))
            .await?;
        Ok(())
    }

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
