use serde::Serialize;
use utoipa::{ToResponse, ToSchema};

/// What the server did with a payment notification.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostStripeWebhookResponse {
    /// `true` when this notification was already handled before.
    pub duplicate: bool,
}
