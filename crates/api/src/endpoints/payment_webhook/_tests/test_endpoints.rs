use super::*;
use axum::{
    Router,
    body::Body,
    extract::FromRef,
    http::{Request, StatusCode},
    routing::post,
};
use cache::backends::hash_map::HashMapCache;
use payment::testing::{DEFAULT_WEBHOOK_SECRET, InMemoryPayments, sign_webhook};
use tower::ServiceExt;

#[derive(Clone)]
struct WebhookState {
    payment: Arc<RwLock<dyn PaymentGateway>>,
    cache: Arc<RwLock<dyn Cache>>,
}

impl FromRef<WebhookState> for Arc<RwLock<dyn PaymentGateway>> {
    fn from_ref(state: &WebhookState) -> Self {
        state.payment.clone()
    }
}

impl FromRef<WebhookState> for Arc<RwLock<dyn Cache>> {
    fn from_ref(state: &WebhookState) -> Self {
        state.cache.clone()
    }
}

fn router() -> Router {
    Router::new()
        .route("/payment/webhooks/stripe", post(stripe_webhook))
        .with_state(WebhookState {
            payment: Arc::new(RwLock::new(InMemoryPayments::default())),
            cache: Arc::new(RwLock::new(HashMapCache::default())),
        })
}

fn notification(payload: &str, signature: Option<&str>) -> Request<Body> {
    let mut request = Request::post("/payment/webhooks/stripe");
    if let Some(signature) = signature {
        request = request.header(SIGNATURE_HEADER, signature);
    }
    request.body(Body::from(payload.to_owned())).expect("building the request")
}

fn signed_now(payload: &str) -> String {
    sign_webhook(DEFAULT_WEBHOOK_SECRET, chrono::Utc::now().timestamp(), payload.as_bytes())
}

async fn body_text(response: axum::response::Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("reading the body");
    String::from_utf8(bytes.to_vec()).expect("a UTF-8 body")
}

const PAYLOAD: &str = r#"{"id":"evt_endpoint","type":"unknown.kind"}"#;

#[tokio::test]
async fn test_a_signed_notification_is_handled() {
    let response = router()
        .oneshot(notification(PAYLOAD, Some(&signed_now(PAYLOAD))))
        .await
        .expect("the router answers");

    let status = response.status();
    let body = body_text(response).await;

    assert_eq!(status, StatusCode::OK, "status was {status}, body {body}");
    assert_eq!(body, r#"{"duplicate":false}"#, "body was {body}");
}

#[tokio::test]
async fn test_a_repeated_notification_is_reported_as_a_duplicate() {
    let app = router();
    let signature = signed_now(PAYLOAD);

    app.clone()
        .oneshot(notification(PAYLOAD, Some(&signature)))
        .await
        .expect("the first delivery");
    let response = app
        .oneshot(notification(PAYLOAD, Some(&signature)))
        .await
        .expect("the second delivery");

    let status = response.status();
    let body = body_text(response).await;

    assert_eq!(status, StatusCode::OK, "status was {status}, body {body}");
    assert_eq!(body, r#"{"duplicate":true}"#, "body was {body}");
}

#[tokio::test]
async fn test_a_notification_signed_with_another_secret_is_refused() {
    let forged = sign_webhook("whsec_forged", chrono::Utc::now().timestamp(), PAYLOAD.as_bytes());

    let response = router()
        .oneshot(notification(PAYLOAD, Some(&forged)))
        .await
        .expect("the router answers");

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "a forged notification must answer 400, got {}",
        response.status()
    );
}

#[tokio::test]
async fn test_a_notification_without_a_signature_is_refused() {
    let response = router()
        .oneshot(notification(PAYLOAD, None))
        .await
        .expect("the router answers");

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "an unsigned notification must answer 400, got {}",
        response.status()
    );
}

#[tokio::test]
async fn test_a_tampered_notification_is_refused() {
    let signature = signed_now(PAYLOAD);
    let tampered = PAYLOAD.replace("evt_endpoint", "evt_other");

    let response = router()
        .oneshot(notification(&tampered, Some(&signature)))
        .await
        .expect("the router answers");

    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "a tampered notification must answer 400, got {}",
        response.status()
    );
}
