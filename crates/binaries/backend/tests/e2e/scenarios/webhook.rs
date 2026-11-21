use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use payment::testing::sign_webhook;
use reqwest::StatusCode;
use serde_json::Value;
use uuid::Uuid;

use crate::Stack;
use crate::backend::STRIPE_WEBHOOK_SECRET;
use crate::session::anonymous;

const WEBHOOK_PATH: &str = "/api/payment/webhooks/stripe";
const SIGNATURE_HEADER: &str = "stripe-signature";

fn event(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","object":"event","created":1700000000,"livemode":false,"pending_webhooks":0,"type":"unknown.kind","data":{{"object":{{}}}}}}"#
    )
}

fn now() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    i64::try_from(seconds).expect("timestamp")
}

async fn deliver(
    stack: &Stack,
    body: String,
    signature: Option<String>,
) -> reqwest::Response {
    let mut request = anonymous().post(stack.backend.url(WEBHOOK_PATH)).body(body);
    if let Some(signature) = signature {
        request = request.header(SIGNATURE_HEADER, signature);
    }
    request.send().await.expect("webhook request")
}

pub async fn a_missing_signature_is_refused(stack: Arc<Stack>) {
    let response = deliver(&stack, event("evt_unsigned"), None).await;

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "answered {}",
        response.status()
    );
}

pub async fn a_forged_signature_is_refused(stack: Arc<Stack>) {
    let body = event("evt_forged");
    let forged = sign_webhook("whsec_not_the_secret", now(), body.as_bytes());

    let response = deliver(&stack, body, Some(forged)).await;

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "answered {}",
        response.status()
    );
}

pub async fn an_old_signature_is_refused(stack: Arc<Stack>) {
    let body = event("evt_old");
    let old = sign_webhook(STRIPE_WEBHOOK_SECRET, now() - 3600, body.as_bytes());

    let response = deliver(&stack, body, Some(old)).await;

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "answered {}",
        response.status()
    );
}

pub async fn an_oversized_body_is_refused(stack: Arc<Stack>) {
    let body = "x".repeat(300 * 1024);
    let signature = sign_webhook(STRIPE_WEBHOOK_SECRET, now(), body.as_bytes());

    let response = deliver(&stack, body, Some(signature)).await;

    assert_eq!(
        response.status(),
        StatusCode::PAYLOAD_TOO_LARGE,
        "a 300 KiB notification must be refused, answered {}",
        response.status()
    );
}

pub async fn a_signed_event_is_handled_once(stack: Arc<Stack>) {
    let body = event(&format!("evt_{}", Uuid::new_v4().simple()));
    let signature = sign_webhook(STRIPE_WEBHOOK_SECRET, now(), body.as_bytes());

    let first = deliver(&stack, body.clone(), Some(signature.clone())).await;
    let first_status = first.status();
    let first_body: Value = first.json().await.expect("first body");
    let second = deliver(&stack, body, Some(signature)).await;
    let second_status = second.status();
    let second_body: Value = second.json().await.expect("second body");

    assert_eq!(
        first_status,
        StatusCode::OK,
        "first delivery answered {first_status}: {first_body}"
    );
    assert_eq!(
        first_body["duplicate"], false,
        "first delivery was a duplicate: {first_body}"
    );
    assert_eq!(
        second_status,
        StatusCode::OK,
        "second delivery answered {second_status}"
    );
    assert_eq!(
        second_body["duplicate"], true,
        "redis did not remember the event: {second_body}"
    );
}
