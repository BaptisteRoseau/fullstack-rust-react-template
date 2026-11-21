//! In-memory payment gateway for tests. It runs the same trait suite as the real backends.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, KeyInit, Mac};
use secrecy::{ExposeSecret, SecretString};
use sha2::Sha256;
use url::Url;

use crate::error::PaymentError;
use crate::ids::{
    CustomerId, EventId, IdempotencyKey, InvoiceId, PaymentId, PaymentMethodId, PlanId,
    RefundId, SubscriptionId,
};
use crate::money::Money;
use crate::traits::{
    Customers, Invoices, PaymentMethods, Payments, Subscriptions, Webhooks,
};
use crate::types::{
    CancelAt, CardBrand, CardUpdate, ClientSecret, Customer, Invoice, InvoiceLine,
    InvoiceStatus, NewCustomer, NewInvoice, Page, Payment, PaymentEvent, PaymentRequest,
    PaymentStatus, Refund, RefundStatus, SavedCard, SetupSession, Subscription,
    SubscriptionRequest, SubscriptionStatus,
};

const WEBHOOK_TOLERANCE_SECONDS: i64 = 300;
const BILLING_PERIOD_DAYS: i64 = 30;

type HmacSha256 = Hmac<Sha256>;

/// Builds a `t=<timestamp>,v1=<hex hmac>` header, the scheme Stripe and this double both verify.
pub fn sign_webhook(secret: &str, timestamp: i64, payload: &[u8]) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac accepts any key size");
    mac.update(format!("{timestamp}.").as_bytes());
    mac.update(payload);
    format!(
        "t={timestamp},v1={}",
        hex::encode(mac.finalize().into_bytes())
    )
}

struct PaymentRecord {
    payment: Payment,
    refunded: Money,
}

#[derive(Default)]
struct State {
    next_id: u64,
    customers: HashMap<CustomerId, Customer>,
    cards: HashMap<CustomerId, Vec<SavedCard>>,
    payments: HashMap<PaymentId, PaymentRecord>,
    subscriptions: HashMap<SubscriptionId, Subscription>,
    invoices: Vec<Invoice>,
    replays: HashMap<String, (String, Box<dyn Any + Send + Sync>)>,
}

impl State {
    fn next_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}_mem_{}", self.next_id)
    }

    fn require_customer(&self, id: &CustomerId) -> Result<(), PaymentError> {
        if self.customers.contains_key(id) {
            return Ok(());
        }
        Err(PaymentError::NotFound(format!("customer {id}")))
    }

    fn has_card(&self, customer: &CustomerId, card: &PaymentMethodId) -> bool {
        self.cards
            .get(customer)
            .is_some_and(|cards| cards.iter().any(|saved| &saved.id == card))
    }
}

pub struct InMemoryPayments {
    state: Mutex<State>,
    webhook_secret: SecretString,
}

impl Default for InMemoryPayments {
    fn default() -> Self {
        Self::new(DEFAULT_WEBHOOK_SECRET)
    }
}

pub const DEFAULT_WEBHOOK_SECRET: &str = "whsec_in_memory";

impl InMemoryPayments {
    pub fn new(webhook_secret: &str) -> Self {
        Self {
            state: Mutex::default(),
            webhook_secret: SecretString::from(webhook_secret.to_owned()),
        }
    }

    /// Stands in for the browser: the real flow attaches a card without the backend seeing it.
    pub fn add_card(
        &self,
        customer: &CustomerId,
        brand: CardBrand,
        last4: &str,
        expiry_month: u8,
        expiry_year: u16,
    ) -> Result<PaymentMethodId, PaymentError> {
        let mut state = self.lock();
        state.require_customer(customer)?;
        let id = PaymentMethodId::new(state.next_id("pm"));
        let cards = state.cards.entry(customer.clone()).or_default();
        cards.push(SavedCard {
            id: id.clone(),
            brand,
            last4: last4.to_owned(),
            expiry_month,
            expiry_year,
            is_default: cards.is_empty(),
        });
        Ok(id)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("in-memory payments lock poisoned")
    }

    fn once<T, F>(
        &self,
        key: &IdempotencyKey,
        fingerprint: String,
        run: F,
    ) -> Result<T, PaymentError>
    where
        T: Clone + Send + Sync + 'static,
        F: FnOnce(&mut State) -> Result<T, PaymentError>,
    {
        let mut state = self.lock();
        if let Some((stored_fingerprint, stored)) = state.replays.get(key.as_str()) {
            if *stored_fingerprint != fingerprint {
                return Err(PaymentError::IdempotencyConflict);
            }
            return stored
                .downcast_ref::<T>()
                .cloned()
                .ok_or(PaymentError::IdempotencyConflict);
        }
        let result = run(&mut state)?;
        state.replays.insert(
            key.as_str().to_owned(),
            (fingerprint, Box::new(result.clone())),
        );
        Ok(result)
    }
}

fn require_positive(amount: &Money) -> Result<(), PaymentError> {
    if !amount.is_positive() {
        return Err(PaymentError::NonPositiveAmount);
    }
    amount.try_to_minor_units()?;
    Ok(())
}

fn invalid_state(message: &str) -> PaymentError {
    PaymentError::InvalidState(message.to_owned())
}

#[async_trait]
impl Customers for InMemoryPayments {
    async fn create_customer(
        &self,
        customer: &NewCustomer,
        key: &IdempotencyKey,
    ) -> Result<Customer, PaymentError> {
        self.once(key, format!("create_customer:{customer:?}"), |state| {
            let created = Customer {
                id: CustomerId::new(state.next_id("cus")),
                email: customer.email.clone(),
                name: customer.name.clone(),
                metadata: customer.metadata.clone(),
            };
            state.customers.insert(created.id.clone(), created.clone());
            Ok(created)
        })
    }

    async fn get_customer(&self, id: &CustomerId) -> Result<Customer, PaymentError> {
        self.lock()
            .customers
            .get(id)
            .cloned()
            .ok_or_else(|| PaymentError::NotFound(format!("customer {id}")))
    }

    async fn delete_customer(
        &self,
        id: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        self.once(key, format!("delete_customer:{id}"), |state| {
            state.require_customer(id)?;
            state.customers.remove(id);
            state.cards.remove(id);
            Ok(())
        })
    }
}

#[async_trait]
impl Payments for InMemoryPayments {
    async fn create_payment(
        &self,
        request: &PaymentRequest,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        require_positive(&request.amount)?;
        self.once(key, format!("create_payment:{request:?}"), |state| {
            state.require_customer(&request.customer)?;
            let (status, client_secret) = match &request.payment_method {
                Some(card) if state.has_card(&request.customer, card) => {
                    (PaymentStatus::Succeeded, None)
                }
                Some(card) => return Err(PaymentError::NotFound(format!("card {card}"))),
                None => (
                    PaymentStatus::RequiresPaymentMethod,
                    Some(ClientSecret::new(state.next_id("pi_secret"))),
                ),
            };
            let payment = Payment {
                id: PaymentId::new(state.next_id("pi")),
                amount: request.amount,
                status,
                client_secret,
                created_at: Utc::now(),
            };
            state.payments.insert(
                payment.id.clone(),
                PaymentRecord {
                    payment: payment.clone(),
                    refunded: Money::from_minor(0, request.amount.currency()),
                },
            );
            Ok(payment)
        })
    }

    async fn get_payment(&self, id: &PaymentId) -> Result<Payment, PaymentError> {
        self.lock()
            .payments
            .get(id)
            .map(|record| record.payment.clone())
            .ok_or_else(|| PaymentError::NotFound(format!("payment {id}")))
    }

    async fn cancel_payment(
        &self,
        id: &PaymentId,
        key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        self.once(key, format!("cancel_payment:{id}"), |state| {
            let record = state
                .payments
                .get_mut(id)
                .ok_or_else(|| PaymentError::NotFound(format!("payment {id}")))?;
            if record.payment.status != PaymentStatus::RequiresPaymentMethod {
                return Err(invalid_state("only an unpaid payment can be canceled"));
            }
            record.payment.status = PaymentStatus::Canceled;
            record.payment.client_secret = None;
            Ok(record.payment.clone())
        })
    }

    async fn refund_payment(
        &self,
        id: &PaymentId,
        amount: Option<&Money>,
        key: &IdempotencyKey,
    ) -> Result<Refund, PaymentError> {
        if let Some(amount) = amount {
            require_positive(amount)?;
        }
        self.once(key, format!("refund_payment:{id}:{amount:?}"), |state| {
            let refund_id = RefundId::new(state.next_id("re"));
            let record = state
                .payments
                .get_mut(id)
                .ok_or_else(|| PaymentError::NotFound(format!("payment {id}")))?;
            if record.payment.status != PaymentStatus::Succeeded {
                return Err(invalid_state("only a succeeded payment can be refunded"));
            }
            let remaining = record.payment.amount.sub(record.refunded)?;
            let refund_amount = amount.copied().unwrap_or(remaining);
            if refund_amount.gt(&remaining)? {
                return Err(invalid_state("refund exceeds the refundable amount"));
            }
            record.refunded = record.refunded.add(refund_amount)?;
            Ok(Refund {
                id: refund_id,
                payment: id.clone(),
                amount: refund_amount,
                status: RefundStatus::Succeeded,
            })
        })
    }
}

#[async_trait]
impl PaymentMethods for InMemoryPayments {
    async fn begin_card_setup(
        &self,
        customer: &CustomerId,
        key: &IdempotencyKey,
    ) -> Result<SetupSession, PaymentError> {
        self.once(key, format!("begin_card_setup:{customer}"), |state| {
            state.require_customer(customer)?;
            Ok(SetupSession {
                client_secret: ClientSecret::new(state.next_id("seti_secret")),
            })
        })
    }

    async fn list_cards(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<SavedCard>, PaymentError> {
        let state = self.lock();
        state.require_customer(customer)?;
        Ok(state.cards.get(customer).cloned().unwrap_or_default())
    }

    async fn update_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        update: &CardUpdate,
        key: &IdempotencyKey,
    ) -> Result<SavedCard, PaymentError> {
        self.once(
            key,
            format!("update_card:{customer}:{id}:{update:?}"),
            |state| {
                if update
                    .expiry_month
                    .is_some_and(|month| !(1..=12).contains(&month))
                {
                    return Err(invalid_state("expiry month must be between 1 and 12"));
                }
                state.require_customer(customer)?;
                let card = state
                    .cards
                    .get_mut(customer)
                    .and_then(|cards| cards.iter_mut().find(|saved| &saved.id == id))
                    .ok_or_else(|| PaymentError::NotFound(format!("card {id}")))?;
                card.expiry_month = update.expiry_month.unwrap_or(card.expiry_month);
                card.expiry_year = update.expiry_year.unwrap_or(card.expiry_year);
                Ok(card.clone())
            },
        )
    }

    async fn set_default_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        self.once(key, format!("set_default_card:{customer}:{id}"), |state| {
            state.require_customer(customer)?;
            if !state.has_card(customer, id) {
                return Err(PaymentError::NotFound(format!("card {id}")));
            }
            for card in state.cards.entry(customer.clone()).or_default() {
                card.is_default = &card.id == id;
            }
            Ok(())
        })
    }

    async fn remove_card(
        &self,
        customer: &CustomerId,
        id: &PaymentMethodId,
        key: &IdempotencyKey,
    ) -> Result<(), PaymentError> {
        self.once(key, format!("remove_card:{customer}:{id}"), |state| {
            state.require_customer(customer)?;
            if !state.has_card(customer, id) {
                return Err(PaymentError::NotFound(format!("card {id}")));
            }
            state
                .cards
                .entry(customer.clone())
                .or_default()
                .retain(|card| &card.id != id);
            Ok(())
        })
    }
}

#[async_trait]
impl Subscriptions for InMemoryPayments {
    async fn create_subscription(
        &self,
        request: &SubscriptionRequest,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        if request.quantity == 0 {
            return Err(invalid_state("quantity must be at least 1"));
        }
        self.once(key, format!("create_subscription:{request:?}"), |state| {
            state.require_customer(&request.customer)?;
            if let Some(card) = &request.payment_method
                && !state.has_card(&request.customer, card)
            {
                return Err(PaymentError::NotFound(format!("card {card}")));
            }
            let has_default_card = state
                .cards
                .get(&request.customer)
                .is_some_and(|cards| cards.iter().any(|card| card.is_default));
            let (status, period_days) = match request.trial_days {
                Some(days) => (SubscriptionStatus::Trialing, i64::from(days)),
                None if request.payment_method.is_some() || has_default_card => {
                    (SubscriptionStatus::Active, BILLING_PERIOD_DAYS)
                }
                None => (SubscriptionStatus::Incomplete, BILLING_PERIOD_DAYS),
            };
            let subscription = Subscription {
                id: SubscriptionId::new(state.next_id("sub")),
                customer: request.customer.clone(),
                plan: request.plan.clone(),
                status,
                current_period_end: Utc::now() + Duration::days(period_days),
                cancel_at_period_end: false,
            };
            state
                .subscriptions
                .insert(subscription.id.clone(), subscription.clone());
            Ok(subscription)
        })
    }

    async fn get_subscription(
        &self,
        id: &SubscriptionId,
    ) -> Result<Subscription, PaymentError> {
        self.lock()
            .subscriptions
            .get(id)
            .cloned()
            .ok_or_else(|| PaymentError::NotFound(format!("subscription {id}")))
    }

    async fn list_subscriptions(
        &self,
        customer: &CustomerId,
    ) -> Result<Vec<Subscription>, PaymentError> {
        let state = self.lock();
        state.require_customer(customer)?;
        let mut found: Vec<Subscription> = state
            .subscriptions
            .values()
            .filter(|subscription| &subscription.customer == customer)
            .cloned()
            .collect();
        found.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(found)
    }

    async fn change_plan(
        &self,
        id: &SubscriptionId,
        plan: &PlanId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        self.once(key, format!("change_plan:{id}:{plan}"), |state| {
            let subscription = live_subscription(state, id)?;
            subscription.plan = plan.clone();
            Ok(subscription.clone())
        })
    }

    async fn cancel_subscription(
        &self,
        id: &SubscriptionId,
        when: CancelAt,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        self.once(key, format!("cancel_subscription:{id}:{when:?}"), |state| {
            let subscription = live_subscription(state, id)?;
            match when {
                CancelAt::Immediately => {
                    subscription.status = SubscriptionStatus::Canceled
                }
                CancelAt::PeriodEnd => subscription.cancel_at_period_end = true,
            }
            Ok(subscription.clone())
        })
    }

    async fn resume_subscription(
        &self,
        id: &SubscriptionId,
        key: &IdempotencyKey,
    ) -> Result<Subscription, PaymentError> {
        self.once(key, format!("resume_subscription:{id}"), |state| {
            let subscription = live_subscription(state, id)?;
            subscription.cancel_at_period_end = false;
            Ok(subscription.clone())
        })
    }
}

fn live_subscription<'a>(
    state: &'a mut State,
    id: &SubscriptionId,
) -> Result<&'a mut Subscription, PaymentError> {
    let subscription = state
        .subscriptions
        .get_mut(id)
        .ok_or_else(|| PaymentError::NotFound(format!("subscription {id}")))?;
    if subscription.status == SubscriptionStatus::Canceled {
        return Err(invalid_state("the subscription is already canceled"));
    }
    Ok(subscription)
}

fn invoice_in<'a>(
    state: &'a mut State,
    id: &InvoiceId,
) -> Result<&'a mut Invoice, PaymentError> {
    state
        .invoices
        .iter_mut()
        .find(|invoice| &invoice.id == id)
        .ok_or_else(|| PaymentError::NotFound(format!("invoice {id}")))
}

fn hosted_url(id: &InvoiceId, suffix: &str) -> Option<Url> {
    Url::parse(&format!("https://invoices.example.test/{id}{suffix}")).ok()
}

#[async_trait]
impl Invoices for InMemoryPayments {
    async fn create_invoice(
        &self,
        invoice: &NewInvoice,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        let Some(first_line) = invoice.lines.first() else {
            return Err(invalid_state("an invoice needs at least one line"));
        };
        let currency = first_line.amount.currency();
        let mut total = Money::from_minor(0, currency);
        for line in &invoice.lines {
            require_positive(&line.amount)?;
            total = total.add(line.amount.mul(line.quantity)?)?;
        }
        self.once(key, format!("create_invoice:{invoice:?}"), |state| {
            state.require_customer(&invoice.customer)?;
            let id = InvoiceId::new(state.next_id("in"));
            let created = Invoice {
                id,
                customer: invoice.customer.clone(),
                status: InvoiceStatus::Draft,
                total,
                amount_due: total,
                lines: invoice
                    .lines
                    .iter()
                    .map(|line| InvoiceLine {
                        description: line.description.clone(),
                        amount: line.amount,
                        quantity: line.quantity,
                    })
                    .collect(),
                hosted_url: None,
                pdf_url: None,
                issued_at: None,
            };
            state.invoices.push(created.clone());
            Ok(created)
        })
    }

    async fn finalize_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        self.once(key, format!("finalize_invoice:{id}"), |state| {
            let invoice = invoice_in(state, id)?;
            if invoice.status != InvoiceStatus::Draft {
                return Err(invalid_state("only a draft invoice can be finalized"));
            }
            invoice.status = InvoiceStatus::Open;
            invoice.issued_at = Some(Utc::now());
            invoice.hosted_url = hosted_url(id, "");
            invoice.pdf_url = hosted_url(id, "/pdf");
            Ok(invoice.clone())
        })
    }

    async fn get_invoice(&self, id: &InvoiceId) -> Result<Invoice, PaymentError> {
        invoice_in(&mut self.lock(), id).cloned()
    }

    async fn list_invoices(
        &self,
        customer: &CustomerId,
        page: &Page,
    ) -> Result<Vec<Invoice>, PaymentError> {
        let state = self.lock();
        state.require_customer(customer)?;
        let after = page.starting_after.as_deref();
        let mut seen_cursor = after.is_none();
        let mut found = Vec::new();
        for invoice in state
            .invoices
            .iter()
            .rev()
            .filter(|invoice| &invoice.customer == customer)
        {
            if !seen_cursor {
                seen_cursor = after == Some(invoice.id.as_str());
                continue;
            }
            if found.len() == usize::from(page.limit) {
                break;
            }
            found.push(invoice.clone());
        }
        Ok(found)
    }

    async fn void_invoice(
        &self,
        id: &InvoiceId,
        key: &IdempotencyKey,
    ) -> Result<Invoice, PaymentError> {
        self.once(key, format!("void_invoice:{id}"), |state| {
            let invoice = invoice_in(state, id)?;
            if !matches!(invoice.status, InvoiceStatus::Draft | InvoiceStatus::Open) {
                return Err(invalid_state("only a draft or open invoice can be voided"));
            }
            invoice.status = InvoiceStatus::Void;
            Ok(invoice.clone())
        })
    }

    async fn download_invoice_pdf(
        &self,
        id: &InvoiceId,
    ) -> Result<Vec<u8>, PaymentError> {
        let mut state = self.lock();
        let invoice = invoice_in(&mut state, id)?;
        if invoice.pdf_url.is_none() {
            return Err(invalid_state("a draft invoice has no PDF yet"));
        }
        Ok(format!("%PDF-1.4\n% invoice {id}\n").into_bytes())
    }
}

impl Webhooks for InMemoryPayments {
    fn parse_event(
        &self,
        payload: &[u8],
        signature_header: &str,
    ) -> Result<PaymentEvent, PaymentError> {
        let (timestamp, signature) = split_header(signature_header)?;
        let mut mac =
            HmacSha256::new_from_slice(self.webhook_secret.expose_secret().as_bytes())
                .map_err(|_| PaymentError::Config("invalid webhook secret".to_owned()))?;
        mac.update(format!("{timestamp}.").as_bytes());
        mac.update(payload);
        mac.verify_slice(&signature)
            .map_err(|_| PaymentError::InvalidSignature)?;

        let signed_at = DateTime::from_timestamp(timestamp, 0)
            .ok_or(PaymentError::InvalidSignature)?;
        if (Utc::now() - signed_at).num_seconds().abs() > WEBHOOK_TOLERANCE_SECONDS {
            return Err(PaymentError::StaleWebhook);
        }

        let body: serde_json::Value = serde_json::from_slice(payload)
            .map_err(|error| PaymentError::Provider(error.to_string()))?;
        let text = |field: &str| {
            body.get(field)
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_owned()
        };
        Ok(PaymentEvent::Ignored {
            id: EventId::new(text("id")),
            kind: text("type"),
        })
    }
}

fn split_header(header: &str) -> Result<(i64, Vec<u8>), PaymentError> {
    let mut timestamp = None;
    let mut signature = None;
    for part in header.split(',') {
        match part.split_once('=') {
            Some(("t", value)) => timestamp = value.parse::<i64>().ok(),
            Some(("v1", value)) => signature = hex::decode(value).ok(),
            _ => {}
        }
    }
    timestamp
        .zip(signature)
        .ok_or(PaymentError::InvalidSignature)
}
