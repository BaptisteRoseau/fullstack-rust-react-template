use std::sync::Arc;

use axum::{body::Bytes, extract::State, http::HeaderMap, response::Json};
use cache::Cache;
use payment::PaymentGateway;
use tokio::sync::RwLock;

use super::models::PostStripeWebhookResponse;
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
};

crate::endpoints::macros::declare_tag!(
    "Payment Notifications",
    "Instant payment notifications sent by the payment provider."
);

const SIGNATURE_HEADER: &str = "stripe-signature";

/// Receive a notification from Stripe.
///
/// Called by Stripe only. It needs no login: the signature in the `Stripe-Signature` header,
/// made with the webhook secret, is the proof. Answers 200 once the notification is handled, and
/// also when it was handled before, so Stripe stops sending it again.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    post,
    path = "/payment/webhooks/stripe",
    tag = TAG,
    security(()),
    request_body(content = String, content_type = "application/json", description = "The raw event, exactly as Stripe sent it."),
    responses(
        (status = OK, body = PostStripeWebhookResponse, description = "The notification was handled."),
        (status = BAD_REQUEST, body = ApiErrorResponse, description = "The signature is missing, wrong or too old."),
        (status = SERVICE_UNAVAILABLE, body = ApiErrorResponse, description = "Notifications are not set up on this server."),
    ),
)]
pub(crate) async fn stripe_webhook(
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    State(cache): State<Arc<RwLock<dyn Cache>>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<PostStripeWebhookResponse>, ApiError> {
    let signature = headers
        .get(SIGNATURE_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let outcome =
        app_core::payment::handle_payment_event(&payment, &cache, &body, signature)
            .await?;
    Ok(Json(PostStripeWebhookResponse {
        duplicate: outcome == app_core::payment::EventOutcome::Duplicate,
    }))
}

test_utils::tests_file!("_tests/test_endpoints.rs");
