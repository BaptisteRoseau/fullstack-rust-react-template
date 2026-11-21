use std::sync::Arc;

use reqwest::StatusCode;
use serde_json::Value;

use crate::Stack;
use crate::session::anonymous;

pub async fn backend_answers_ping(stack: Arc<Stack>) {
    let response = anonymous()
        .get(stack.backend.url("/api/ping"))
        .send()
        .await
        .expect("ping");

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "ping answered {}",
        response.status()
    );
}

pub async fn openapi_lists_the_payment_endpoints(stack: Arc<Stack>) {
    let document: Value = anonymous()
        .get(stack.backend.url("/v1/docs/openapi.json"))
        .send()
        .await
        .expect("openapi request")
        .json()
        .await
        .expect("openapi body");

    for path in [
        "/payment/cards",
        "/payment/cards/setup",
        "/payment/invoices",
        "/payment/subscriptions",
        "/payment/webhooks/stripe",
    ] {
        assert!(
            document["paths"].get(path).is_some(),
            "the OpenAPI document has no {path}, paths: {:?}",
            document["paths"]
                .as_object()
                .map(|paths| paths.keys().collect::<Vec<_>>())
        );
    }
}

pub async fn payment_endpoints_refuse_anonymous_callers(stack: Arc<Stack>) {
    let client = anonymous();
    for (method, path) in [
        ("GET", "/api/payment/cards"),
        ("POST", "/api/payment/cards/setup"),
        ("GET", "/api/payment/invoices"),
        ("GET", "/api/payment/subscriptions"),
        ("POST", "/api/payment/subscriptions/sub_1/cancel"),
    ] {
        let response = client
            .request(method.parse().expect("method"), stack.backend.url(path))
            .send()
            .await
            .unwrap_or_else(|error| panic!("{method} {path} failed: {error}"));

        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {path} must refuse anonymous callers, answered {}",
            response.status()
        );
    }
}
