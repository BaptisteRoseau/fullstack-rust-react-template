use std::sync::Arc;

use reqwest::StatusCode;
use serde_json::Value;

use crate::Stack;
use crate::session::{Session, login};

async fn session_with_customer(stack: &Stack) -> Session {
    let session = login(&stack.backend).await;
    let response = session
        .client
        .post(stack.backend.url("/api/payment/cards/setup"))
        .send()
        .await
        .expect("card setup request");
    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "card setup answered {}",
        response.status()
    );
    session
}

async fn linked_customers(stack: &Stack, session: &Session) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT provider_customer_id FROM payment_customer WHERE user_id = $1",
    )
    .bind(session.user_id)
    .fetch_all(&stack.containers.pool)
    .await
    .expect("reading payment_customer")
}

pub async fn card_setup_creates_and_reuses_the_customer(stack: Arc<Stack>) {
    let session = login(&stack.backend).await;
    let setup = || async {
        session
            .client
            .post(stack.backend.url("/api/payment/cards/setup"))
            .send()
            .await
            .expect("card setup request")
    };

    let first = setup().await;
    let status = first.status();
    let body: Value = first.json().await.expect("card setup body");
    assert_eq!(
        status,
        StatusCode::CREATED,
        "first setup answered {status}: {body}"
    );
    assert!(
        body["clientSecret"]
            .as_str()
            .is_some_and(|secret| !secret.is_empty()),
        "no client secret in {body}"
    );
    let after_first = linked_customers(&stack, &session).await;
    assert_eq!(
        after_first.len(),
        1,
        "expected one customer link, got {after_first:?}"
    );

    setup().await;
    let after_second = linked_customers(&stack, &session).await;
    assert_eq!(
        after_second, after_first,
        "a second setup changed the customer link: {after_first:?} then {after_second:?}"
    );
}

pub async fn cards_come_from_the_provider(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    let response = session
        .client
        .get(stack.backend.url("/api/payment/cards"))
        .send()
        .await
        .expect("list cards request");
    let status = response.status();
    let body: Value = response.json().await.expect("list cards body");

    assert_eq!(
        status,
        StatusCode::OK,
        "list cards answered {status}: {body}"
    );
    assert!(
        body.is_array(),
        "expected a JSON array of cards, got {body}"
    );
}

async fn assert_lists_an_array(stack: &Stack, session: &Session, path: &str) {
    let response = session
        .client
        .get(stack.backend.url(path))
        .send()
        .await
        .unwrap_or_else(|error| panic!("GET {path} failed: {error}"));
    let status = response.status();
    let body: Value = response.json().await.expect("list body");

    assert_eq!(
        status,
        StatusCode::OK,
        "GET {path} answered {status}: {body}"
    );
    assert!(
        body.is_array(),
        "GET {path} should answer an array, got {body}"
    );
}

pub async fn invoices_are_listed(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    assert_lists_an_array(&stack, &session, "/api/payment/invoices").await;
}

pub async fn subscriptions_are_listed(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    assert_lists_an_array(&stack, &session, "/api/payment/subscriptions").await;
}

pub async fn an_unknown_card_is_not_found(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    let removed = session
        .client
        .delete(stack.backend.url("/api/payment/cards/pm_unknown"))
        .send()
        .await
        .expect("remove card request");
    let defaulted = session
        .client
        .put(stack.backend.url("/api/payment/cards/pm_unknown/default"))
        .send()
        .await
        .expect("default card request");

    assert_eq!(
        removed.status(),
        StatusCode::NOT_FOUND,
        "remove answered {}",
        removed.status()
    );
    assert_eq!(
        defaulted.status(),
        StatusCode::NOT_FOUND,
        "set default answered {}",
        defaulted.status()
    );
}

pub async fn an_invoice_of_someone_else_is_not_found(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    let response = session
        .client
        .get(
            stack
                .backend
                .url("/api/payment/invoices/in_someone_else/pdf"),
        )
        .send()
        .await
        .expect("invoice pdf request");

    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "stripe-mock answers an invoice of another customer, so this must be 404, got {}",
        response.status()
    );
}

pub async fn a_subscription_of_someone_else_is_not_found(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    let response = session
        .client
        .post(
            stack
                .backend
                .url("/api/payment/subscriptions/sub_someone_else/cancel"),
        )
        .send()
        .await
        .expect("cancel subscription request");

    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "stripe-mock answers a subscription of another customer, so this must be 404, got {}",
        response.status()
    );
}

pub async fn hostile_ids_never_reach_the_provider(stack: Arc<Stack>) {
    let session = session_with_customer(&stack).await;

    for path in [
        "/api/payment/invoices/..%2F..%2Fcustomers/pdf",
        "/api/payment/cards/pm_1%3Fexpand%5B%5D%3Dcustomer",
    ] {
        let response = session
            .client
            .delete(stack.backend.url(path))
            .send()
            .await
            .unwrap_or_else(|error| panic!("{path} failed: {error}"));

        assert!(
            response.status() == StatusCode::NOT_FOUND
                || response.status() == StatusCode::METHOD_NOT_ALLOWED,
            "{path} must be refused before reaching Stripe, answered {}",
            response.status()
        );
    }
}
