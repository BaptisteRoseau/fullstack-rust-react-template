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
use crate::subscriptions::Subscriptions;
use crate::support::{chargeable_minor_units, composite_subscription, money, segment};
use crate::types::{
    Buyer, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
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
    pub transaction_details: Option<TransactionDetails>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TransactionDetails {
    subscription_details: Option<SubscriptionDetails>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubscriptionDetails {
    subscription_id: String,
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
        subscription: subscription_of(transaction),
        amount: money(transaction.amount, &transaction.currency)?,
        status: payment_state(&transaction.detailed_status),
        created_at: Some(transaction.creation_date),
    })
}

/// A renewal names its subscription, and carries the card that reaches it.
fn subscription_of(transaction: &Transaction) -> Option<SubscriptionId> {
    let details = transaction.transaction_details.as_ref()?;
    let subscription = &details.subscription_details.as_ref()?.subscription_id;
    let card = transaction.payment_method_token.as_deref()?;
    Some(composite_subscription(card, subscription))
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

/// A payment page to create. A recurring one saves the card for the renewals.
pub(super) struct Order<'a> {
    pub amount: &'a Money,
    pub reference: Uuid,
    pub buyer: &'a Buyer,
    pub return_url: &'a Url,
    pub recurring: bool,
}

impl SystemPay {
    pub(super) async fn open(&self, order: Order<'_>) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(order.amount, self.max_minor_units)?;
        let customer = order.buyer.customer.clone().unwrap_or_else(|| {
            CustomerId::new(order.buyer.reference.simple().to_string())
        });
        let (action, billing) = if order.recurring {
            ("REGISTER_PAY", "monthly")
        } else {
            ("PAYMENT", "once")
        };
        let page: PaymentOrder = self
            .call(
                "Charge/CreatePaymentOrder",
                json!({
                    "amount": minor_units,
                    "currency": order.amount.currency().iso_alpha_code,
                    "orderId": order.reference,
                    "customer": {
                        "reference": customer.as_str(),
                        "email": order.buyer.email,
                    },
                    "formAction": action,
                    "channelOptions": {"channelType": "URL"},
                    "returnMode": "GET",
                    "returnUrl": order.return_url,
                    "metadata": {"reference": order.reference, "billing": billing},
                }),
            )
            .await?;
        Ok(Checkout {
            url: page.payment_url,
            payment: Some(PaymentId::new(order.reference.to_string())),
            customer: Some(customer),
        })
    }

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

    fn subscriptions(&self) -> Option<&dyn Subscriptions> {
        Some(self)
    }

    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        self.open(Order {
            amount: &request.amount,
            reference: request.reference,
            buyer: &request.buyer,
            return_url: &request.return_url,
            recurring: false,
        })
        .await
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
