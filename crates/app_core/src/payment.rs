use std::sync::Arc;

use authenticator::Caller;
use cache::Cache;
use database::Database;
use payment::PaymentGateway;
use payment::ids::{
    CustomerId, IdempotencyKey, InvoiceId, PaymentMethodId, SubscriptionId,
};
use payment::types::{
    CancelAt, Invoice, Metadata, NewCustomer, Page, PaymentEvent, SavedCard,
    SetupSession, Subscription,
};
use tokio::sync::RwLock;
use tracing::info;

use crate::error::CoreError;

const EVENT_MEMORY_SECONDS: u32 = 72 * 60 * 60;

type Gateway = Arc<RwLock<dyn PaymentGateway>>;

/// What happened to a verified payment notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventOutcome {
    Handled,
    Duplicate,
}

/// Starts card entry for the caller, creating their customer at the provider on first use.
pub async fn begin_card_setup(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
) -> Result<SetupSession, CoreError> {
    let customer = ensure_customer(db, gateway, caller).await?;
    let session = gateway
        .read()
        .await
        .begin_card_setup(&customer, &IdempotencyKey::generate())
        .await?;
    Ok(session)
}

/// Lists the caller's saved cards. A caller who never saved one has no customer yet: no card.
pub async fn list_cards(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
) -> Result<Vec<SavedCard>, CoreError> {
    let Some(customer) = existing_customer(db, caller).await? else {
        return Ok(Vec::new());
    };
    Ok(gateway.read().await.list_cards(&customer).await?)
}

/// Makes one of the caller's cards the default. A card of someone else answers `NotFound`.
pub async fn set_default_card(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    card: &PaymentMethodId,
) -> Result<(), CoreError> {
    let customer = ensure_card_owner(db, gateway, caller, card).await?;
    gateway
        .read()
        .await
        .set_default_card(&customer, card, &IdempotencyKey::generate())
        .await?;
    Ok(())
}

/// Removes one of the caller's cards. A card of someone else answers `NotFound`.
pub async fn remove_card(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    card: &PaymentMethodId,
) -> Result<(), CoreError> {
    let customer = ensure_card_owner(db, gateway, caller, card).await?;
    gateway
        .read()
        .await
        .remove_card(&customer, card, &IdempotencyKey::generate())
        .await?;
    Ok(())
}

/// Lists the caller's invoices, newest first.
pub async fn list_invoices(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    page: &Page,
) -> Result<Vec<Invoice>, CoreError> {
    let Some(customer) = existing_customer(db, caller).await? else {
        return Ok(Vec::new());
    };
    Ok(gateway.read().await.list_invoices(&customer, page).await?)
}

/// Downloads the PDF of one of the caller's invoices. Someone else's invoice answers `NotFound`.
pub async fn download_invoice_pdf(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    invoice: &InvoiceId,
) -> Result<Vec<u8>, CoreError> {
    let customer = existing_customer(db, caller)
        .await?
        .ok_or_else(|| CoreError::NotFound(invoice.to_string()))?;
    let found = gateway.read().await.get_invoice(invoice).await?;
    if found.customer != customer {
        return Err(CoreError::NotFound(invoice.to_string()));
    }
    Ok(gateway.read().await.download_invoice_pdf(invoice).await?)
}

/// Lists the caller's subscriptions.
pub async fn list_subscriptions(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
) -> Result<Vec<Subscription>, CoreError> {
    let Some(customer) = existing_customer(db, caller).await? else {
        return Ok(Vec::new());
    };
    Ok(gateway.read().await.list_subscriptions(&customer).await?)
}

/// Stops one of the caller's subscriptions at the end of the paid period. Someone else's
/// subscription answers `NotFound`.
pub async fn cancel_subscription(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    subscription: &SubscriptionId,
) -> Result<Subscription, CoreError> {
    let customer = existing_customer(db, caller)
        .await?
        .ok_or_else(|| CoreError::NotFound(subscription.to_string()))?;
    let found = gateway.read().await.get_subscription(subscription).await?;
    if found.customer != customer {
        return Err(CoreError::NotFound(subscription.to_string()));
    }
    let canceled = gateway
        .read()
        .await
        .cancel_subscription(
            subscription,
            CancelAt::PeriodEnd,
            &IdempotencyKey::generate(),
        )
        .await?;
    Ok(canceled)
}

/// Verifies a payment notification, then handles it once.
///
/// The provider sends an event again until it gets a success answer, so the event id is
/// remembered for 72 hours and a repeat answers [`EventOutcome::Duplicate`]. The id is stored
/// after handling, so an event that failed is handled again on the next delivery. A cache
/// failure only costs a repeat, which handlers must tolerate.
pub async fn handle_payment_event(
    gateway: &Gateway,
    cache: &Arc<RwLock<dyn Cache>>,
    payload: &[u8],
    signature_header: &str,
) -> Result<EventOutcome, CoreError> {
    let event = gateway
        .read()
        .await
        .parse_event(payload, signature_header)?;
    let id = event_id(&event);
    let memory_key = format!("payment:event:{id}");

    if cache.read().await.get_nofail(&memory_key).await.is_some() {
        return Ok(EventOutcome::Duplicate);
    }
    info!(event_id = %id, event = ?event, "Payment event received");
    cache
        .read()
        .await
        .set_nofail(
            &memory_key,
            &serde_json::Value::Bool(true),
            Some(EVENT_MEMORY_SECONDS),
        )
        .await;
    Ok(EventOutcome::Handled)
}

fn event_id(event: &PaymentEvent) -> String {
    match event {
        PaymentEvent::PaymentSucceeded { id, .. }
        | PaymentEvent::PaymentFailed { id, .. }
        | PaymentEvent::PaymentRefunded { id, .. }
        | PaymentEvent::SubscriptionUpdated { id, .. }
        | PaymentEvent::SubscriptionCanceled { id, .. }
        | PaymentEvent::InvoiceFinalized { id, .. }
        | PaymentEvent::InvoicePaid { id, .. }
        | PaymentEvent::InvoicePaymentFailed { id, .. }
        | PaymentEvent::CardUpdated { id, .. }
        | PaymentEvent::Ignored { id, .. } => id.to_string(),
        _ => "unknown".to_owned(),
    }
}

async fn existing_customer(
    db: &Arc<RwLock<dyn Database>>,
    caller: &Caller,
) -> Result<Option<CustomerId>, CoreError> {
    let found = db
        .read()
        .await
        .read_payment_customer_by_user(caller.id)
        .await;
    match found {
        Ok(link) => Ok(Some(CustomerId::new(link.provider_customer_id))),
        Err(error) => match CoreError::from_database(*error) {
            CoreError::NotFound(_) => Ok(None),
            other => Err(other),
        },
    }
}

async fn ensure_customer(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
) -> Result<CustomerId, CoreError> {
    if let Some(customer) = existing_customer(db, caller).await? {
        return Ok(customer);
    }

    let user = db
        .read()
        .await
        .read_user(caller.id)
        .await
        .map_err(|error| CoreError::from_database(*error))?;
    let new_customer = NewCustomer {
        email: user.email,
        name: Some(format!("{} {}", user.first_name, user.last_name)),
        metadata: Metadata::new(
            [("user_id".to_owned(), caller.id.to_string())]
                .into_iter()
                .collect(),
        )?,
    };
    let created = gateway
        .read()
        .await
        .create_customer(
            &new_customer,
            &IdempotencyKey::from_operation("customer", caller.id),
        )
        .await?;

    let linked = db
        .write()
        .await
        .create_payment_customer(caller.id, created.id.to_string())
        .await;
    match linked {
        Ok(link) => Ok(CustomerId::new(link.provider_customer_id)),
        Err(error) if error.is_hash_collision() => existing_customer(db, caller)
            .await?
            .ok_or_else(|| CoreError::NotFound(caller.id.to_string())),
        Err(error) => Err(CoreError::DatabaseError(error)),
    }
}

async fn ensure_card_owner(
    db: &Arc<RwLock<dyn Database>>,
    gateway: &Gateway,
    caller: &Caller,
    card: &PaymentMethodId,
) -> Result<CustomerId, CoreError> {
    let customer = existing_customer(db, caller)
        .await?
        .ok_or_else(|| CoreError::NotFound(card.to_string()))?;
    let cards = gateway.read().await.list_cards(&customer).await?;
    if cards.iter().any(|saved| &saved.id == card) {
        return Ok(customer);
    }
    Err(CoreError::NotFound(card.to_string()))
}
