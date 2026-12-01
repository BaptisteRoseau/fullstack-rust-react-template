use async_trait::async_trait;
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;
use uuid::Uuid;

use super::client::Adyen;
use crate::error::PaymentError;
use crate::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use crate::money::Money;
use crate::payment::PaymentProvider;
use crate::support::{chargeable_minor_units, read_json, segment};
use crate::types::{
    Billing, Checkout, CheckoutRequest, Notification, PaymentPage, PaymentRecord,
    RawNotification,
};
use crate::types::{CardBrand, Page, SavedCard};

#[derive(Deserialize)]
struct PaymentLink {
    url: Url,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredMethods {
    #[serde(default)]
    stored_payment_methods: Vec<StoredMethod>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredMethod {
    id: String,
    brand: Option<String>,
    last_four: Option<String>,
    expiry_month: Option<String>,
    expiry_year: Option<String>,
}

fn to_card(method: StoredMethod) -> Option<SavedCard> {
    let year: u16 = method.expiry_year?.parse().ok()?;
    Some(SavedCard {
        id: PaymentMethodId::new(method.id),
        brand: match method.brand.as_deref() {
            Some("visa") => CardBrand::Visa,
            Some("mc") => CardBrand::Mastercard,
            Some("amex") => CardBrand::Amex,
            Some("discover") => CardBrand::Discover,
            _ => CardBrand::Other,
        },
        last4: method.last_four?,
        expiry_month: method.expiry_month?.parse().ok()?,
        expiry_year: if year < 100 { 2000 + year } else { year },
    })
}

impl Adyen {
    fn json(&self, path: &str, key: Uuid, body: &Value) -> reqwest::RequestBuilder {
        self.request(Method::POST, path)
            .header("Idempotency-Key", key.to_string())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
    }
}

#[async_trait]
impl PaymentProvider for Adyen {
    fn name(&self) -> &'static str {
        "adyen"
    }

    async fn start_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Checkout, PaymentError> {
        let minor_units = chargeable_minor_units(&request.amount, self.max_minor_units)?;
        if request.billing == Billing::Monthly {
            return Err(PaymentError::Unsupported(
                "there are no subscriptions: the merchant charges a stored card",
            ));
        }
        let shopper = request.buyer.customer.clone().unwrap_or_else(|| {
            CustomerId::new(request.buyer.reference.simple().to_string())
        });
        let body = json!({
            "merchantAccount": self.merchant_account,
            "reference": request.reference,
            "amount": {
                "value": minor_units,
                "currency": request.amount.currency().iso_alpha_code,
            },
            "description": request.description,
            "returnUrl": request.return_url,
            "shopperEmail": request.buyer.email,
            "shopperReference": shopper.as_str(),
            "storePaymentMethodMode": "askForConsent",
            "recurringProcessingModel": "CardOnFile",
        });
        let link: PaymentLink =
            read_json(self.json("paymentLinks", request.reference, &body)).await?;
        Ok(Checkout {
            url: link.url,
            payment: None,
            customer: Some(shopper),
        })
    }

    async fn handle_notification(
        &self,
        notification: &RawNotification<'_>,
    ) -> Result<Notification, PaymentError> {
        self.receive(notification.body)
    }

    async fn get_payment(&self, _id: &PaymentId) -> Result<PaymentRecord, PaymentError> {
        Err(PaymentError::Unsupported(
            "a payment is only reported by notifications",
        ))
    }

    async fn refund(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        reference: Uuid,
    ) -> Result<(), PaymentError> {
        let amount =
            amount.ok_or(PaymentError::Unsupported("a refund must name its amount"))?;
        let minor_units = chargeable_minor_units(amount, self.max_minor_units)?;
        let path = format!("payments/{}/refunds", segment(id.as_str())?);
        let body = json!({
            "merchantAccount": self.merchant_account,
            "reference": reference,
            "amount": {
                "value": minor_units,
                "currency": amount.currency().iso_alpha_code,
            },
        });
        let _: Value = read_json(self.json(&path, reference, &body)).await?;
        Ok(())
    }

    async fn cancel_subscription(
        &self,
        _id: &SubscriptionId,
    ) -> Result<(), PaymentError> {
        Err(PaymentError::Unsupported("there are no subscriptions"))
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let request = self.request(Method::GET, "storedPaymentMethods").query(&[
            ("merchantAccount", self.merchant_account.as_str()),
            ("shopperReference", segment(customer.as_str())?),
        ]);
        let methods: StoredMethods = read_json(request).await?;
        Ok(methods
            .stored_payment_methods
            .into_iter()
            .filter_map(to_card)
            .collect())
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        card: &PaymentMethodId,
    ) -> Result<(), PaymentError> {
        let path = format!("storedPaymentMethods/{}", segment(card.as_str())?);
        let request = self.request(Method::DELETE, &path).query(&[
            ("merchantAccount", self.merchant_account.as_str()),
            ("shopperReference", segment(customer.as_str())?),
        ]);
        let _: Value = read_json(request).await?;
        Ok(())
    }

    async fn list_payments(
        &self,
        _customer: &CustomerId,
        _page: &Page,
    ) -> Result<PaymentPage, PaymentError> {
        Err(PaymentError::Unsupported("payments cannot be listed"))
    }
}
