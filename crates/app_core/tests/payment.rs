use std::sync::Arc;

use app_core::error::CoreError;
use app_core::payment::{self as app_payment, EventOutcome};
use authenticator::Caller;
use cache::Cache;
use cache::backends::hash_map::HashMapCache;
use database::Database;
use database::testing::MockDatabase;
use payment::PaymentError;
use payment::PaymentGateway;
use payment::ids::{CustomerId, IdempotencyKey, PaymentMethodId};
use payment::money::{Money, iso};
use payment::testing::{DEFAULT_WEBHOOK_SECRET, InMemoryPayments, sign_webhook};
use payment::traits::{Invoices, Subscriptions};
use payment::types::{
    CardBrand, Metadata, NewInvoice, NewInvoiceLine, Page, SubscriptionRequest,
};
use tokio::sync::RwLock;
use uuid::Uuid;

struct World {
    db: Arc<RwLock<dyn Database>>,
    mock: Arc<RwLock<MockDatabase>>,
    gateway: Arc<RwLock<dyn PaymentGateway>>,
    provider: Arc<RwLock<InMemoryPayments>>,
    cache: Arc<RwLock<dyn Cache>>,
}

fn world() -> World {
    let mock = Arc::new(RwLock::new(MockDatabase::default()));
    let provider = Arc::new(RwLock::new(InMemoryPayments::default()));
    World {
        db: mock.clone(),
        mock,
        gateway: provider.clone(),
        provider,
        cache: Arc::new(RwLock::new(HashMapCache::default())),
    }
}

fn caller(id: Uuid) -> Caller {
    Caller {
        id,
        realm: "test".to_string(),
    }
}

async fn registered_user(world: &World) -> Caller {
    let id = Uuid::new_v4();
    world
        .db
        .write()
        .await
        .register(
            id,
            format!("user-{id}"),
            "John".to_string(),
            "Doe".to_string(),
            format!("{id}@example.com"),
        )
        .await
        .expect("registering a user in the mock database");
    caller(id)
}

async fn customer_of(world: &World, who: &Caller) -> CustomerId {
    let link = world
        .db
        .read()
        .await
        .read_payment_customer_by_user(who.id)
        .await
        .expect("the user should be linked to a customer");
    CustomerId::new(link.provider_customer_id)
}

async fn saved_card(world: &World, who: &Caller) -> PaymentMethodId {
    app_payment::begin_card_setup(&world.db, &world.gateway, who)
        .await
        .expect("begin_card_setup failed");
    let customer = customer_of(world, who).await;
    world
        .provider
        .read()
        .await
        .add_card(&customer, CardBrand::Visa, "4242", 8, 2030)
        .expect("add_card failed")
}

fn fresh_key() -> IdempotencyKey {
    IdempotencyKey::generate()
}

#[tokio::test]
async fn test_card_setup_creates_the_customer_once() {
    let world = world();
    let user = registered_user(&world).await;

    app_payment::begin_card_setup(&world.db, &world.gateway, &user)
        .await
        .expect("first setup");
    let first = customer_of(&world, &user).await;
    app_payment::begin_card_setup(&world.db, &world.gateway, &user)
        .await
        .expect("second setup");
    let second = customer_of(&world, &user).await;

    assert_eq!(first, second, "a second setup created another customer");
    let links = world.mock.read().await.payment_customers_by_user.len();
    assert_eq!(links, 1, "expected one customer link, got {links}");
}

#[tokio::test]
async fn test_card_setup_refuses_an_unknown_user() {
    let world = world();

    let result =
        app_payment::begin_card_setup(&world.db, &world.gateway, &caller(Uuid::new_v4()))
            .await;

    assert!(
        matches!(result, Err(CoreError::NotFound(_))),
        "an unregistered user must answer NotFound, got {result:?}"
    );
}

#[tokio::test]
async fn test_list_cards_is_empty_without_a_customer() {
    let world = world();
    let user = registered_user(&world).await;

    let cards = app_payment::list_cards(&world.db, &world.gateway, &user)
        .await
        .expect("list_cards");

    assert!(cards.is_empty(), "expected no card, got {cards:?}");
    let links = world.mock.read().await.payment_customers_by_user.len();
    assert_eq!(links, 0, "listing cards created a customer link");
}

#[tokio::test]
async fn test_cards_are_listed_and_removed_by_their_owner() {
    let world = world();
    let user = registered_user(&world).await;
    let card = saved_card(&world, &user).await;

    let cards = app_payment::list_cards(&world.db, &world.gateway, &user)
        .await
        .expect("list_cards");
    assert_eq!(cards.len(), 1, "expected one card, got {cards:?}");

    app_payment::remove_card(&world.db, &world.gateway, &user, &card)
        .await
        .expect("remove_card");
    let cards = app_payment::list_cards(&world.db, &world.gateway, &user)
        .await
        .expect("list_cards");
    assert!(cards.is_empty(), "the card is still there: {cards:?}");
}

#[tokio::test]
async fn test_a_card_of_someone_else_answers_not_found() {
    let world = world();
    let owner = registered_user(&world).await;
    let stranger = registered_user(&world).await;
    let card = saved_card(&world, &owner).await;
    app_payment::begin_card_setup(&world.db, &world.gateway, &stranger)
        .await
        .expect("setup");

    let removed =
        app_payment::remove_card(&world.db, &world.gateway, &stranger, &card).await;
    let defaulted =
        app_payment::set_default_card(&world.db, &world.gateway, &stranger, &card).await;

    assert!(
        matches!(removed, Err(CoreError::NotFound(_))),
        "remove gave {removed:?}"
    );
    assert!(
        matches!(defaulted, Err(CoreError::NotFound(_))),
        "set default gave {defaulted:?}"
    );
    let cards = app_payment::list_cards(&world.db, &world.gateway, &owner)
        .await
        .expect("list_cards");
    assert_eq!(cards.len(), 1, "the owner lost the card: {cards:?}");
}

async fn open_invoice(world: &World, customer: &CustomerId) -> payment::ids::InvoiceId {
    let provider = world.provider.read().await;
    let draft = provider
        .create_invoice(
            &NewInvoice {
                customer: customer.clone(),
                lines: vec![NewInvoiceLine {
                    description: "Consulting".to_string(),
                    amount: Money::from_minor(1500, iso::USD),
                    quantity: 1,
                }],
                due_in_days: None,
                metadata: Metadata::default(),
            },
            &fresh_key(),
        )
        .await
        .expect("create_invoice");
    provider
        .finalize_invoice(&draft.id, &fresh_key())
        .await
        .expect("finalize_invoice")
        .id
}

#[tokio::test]
async fn test_invoices_are_listed_and_downloaded_by_their_owner() {
    let world = world();
    let user = registered_user(&world).await;
    app_payment::begin_card_setup(&world.db, &world.gateway, &user)
        .await
        .expect("setup");
    let invoice = open_invoice(&world, &customer_of(&world, &user).await).await;

    let listed =
        app_payment::list_invoices(&world.db, &world.gateway, &user, &Page::default())
            .await
            .expect("list_invoices");
    let pdf =
        app_payment::download_invoice_pdf(&world.db, &world.gateway, &user, &invoice)
            .await
            .expect("download_invoice_pdf");

    assert_eq!(listed.len(), 1, "expected one invoice, got {listed:?}");
    assert!(
        pdf.starts_with(b"%PDF"),
        "not a PDF: {:?}",
        &pdf[..pdf.len().min(8)]
    );
}

#[tokio::test]
async fn test_an_invoice_of_someone_else_answers_not_found() {
    let world = world();
    let owner = registered_user(&world).await;
    let stranger = registered_user(&world).await;
    app_payment::begin_card_setup(&world.db, &world.gateway, &owner)
        .await
        .expect("setup");
    app_payment::begin_card_setup(&world.db, &world.gateway, &stranger)
        .await
        .expect("setup");
    let invoice = open_invoice(&world, &customer_of(&world, &owner).await).await;

    let result =
        app_payment::download_invoice_pdf(&world.db, &world.gateway, &stranger, &invoice)
            .await;

    assert!(
        matches!(result, Err(CoreError::NotFound(_))),
        "someone else's invoice must answer NotFound, got {result:?}"
    );
}

#[tokio::test]
async fn test_a_subscription_is_canceled_by_its_owner_only() {
    let world = world();
    let owner = registered_user(&world).await;
    let stranger = registered_user(&world).await;
    app_payment::begin_card_setup(&world.db, &world.gateway, &owner)
        .await
        .expect("setup");
    app_payment::begin_card_setup(&world.db, &world.gateway, &stranger)
        .await
        .expect("setup");
    let subscription = world
        .provider
        .read()
        .await
        .create_subscription(
            &SubscriptionRequest {
                customer: customer_of(&world, &owner).await,
                plan: payment::ids::PlanId::new("price_basic"),
                quantity: 1,
                payment_method: None,
                trial_days: Some(7),
                metadata: Metadata::default(),
            },
            &fresh_key(),
        )
        .await
        .expect("create_subscription");

    let refused = app_payment::cancel_subscription(
        &world.db,
        &world.gateway,
        &stranger,
        &subscription.id,
    )
    .await;
    let canceled = app_payment::cancel_subscription(
        &world.db,
        &world.gateway,
        &owner,
        &subscription.id,
    )
    .await
    .expect("the owner cancels");

    assert!(
        matches!(refused, Err(CoreError::NotFound(_))),
        "stranger got {refused:?}"
    );
    assert!(
        canceled.cancel_at_period_end,
        "the cancellation is not pending: {canceled:?}"
    );
}

fn event(id: &str) -> Vec<u8> {
    format!(r#"{{"id":"{id}","type":"unknown.kind"}}"#).into_bytes()
}

fn signed(payload: &[u8]) -> String {
    let now = chrono::Utc::now().timestamp();
    sign_webhook(DEFAULT_WEBHOOK_SECRET, now, payload)
}

#[tokio::test]
async fn test_a_payment_event_is_handled_once() {
    let world = world();
    let payload = event("evt_once");

    let first = app_payment::handle_payment_event(
        &world.gateway,
        &world.cache,
        &payload,
        &signed(&payload),
    )
    .await;
    let second = app_payment::handle_payment_event(
        &world.gateway,
        &world.cache,
        &payload,
        &signed(&payload),
    )
    .await;

    assert!(
        matches!(first, Ok(EventOutcome::Handled)),
        "first delivery gave {first:?}"
    );
    assert!(
        matches!(second, Ok(EventOutcome::Duplicate)),
        "second delivery gave {second:?}"
    );
}

#[tokio::test]
async fn test_a_forged_payment_event_is_refused_and_forgotten() {
    let world = world();
    let payload = event("evt_forged");
    let forged = sign_webhook("whsec_wrong", chrono::Utc::now().timestamp(), &payload);

    let refused = app_payment::handle_payment_event(
        &world.gateway,
        &world.cache,
        &payload,
        &forged,
    )
    .await;
    let accepted = app_payment::handle_payment_event(
        &world.gateway,
        &world.cache,
        &payload,
        &signed(&payload),
    )
    .await;

    assert!(
        matches!(
            refused,
            Err(CoreError::PaymentError(PaymentError::InvalidSignature))
        ),
        "a forged event must be refused, got {refused:?}"
    );
    assert!(
        matches!(accepted, Ok(EventOutcome::Handled)),
        "a refused event must not be remembered, got {accepted:?}"
    );
}
