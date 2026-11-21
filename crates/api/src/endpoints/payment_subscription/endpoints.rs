use std::sync::Arc;

use axum::{
    extract::{Path, State},
    response::Json,
};
use database::Database;
use payment::PaymentGateway;
use payment::ids::SubscriptionId;
use tokio::sync::RwLock;

use super::models::GetSubscriptionResponse;
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
    models::UserToken,
};

crate::endpoints::macros::declare_tag!(
    "Payment Subscriptions",
    "List and stop the subscriptions of the logged in user."
);

/// List the subscriptions of the logged in user.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/payment/subscriptions",
    tag = TAG,
    responses(
        (status = OK, body = Vec<GetSubscriptionResponse>, description = "The subscriptions."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn list_subscriptions(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
) -> Result<Json<Vec<GetSubscriptionResponse>>, ApiError> {
    let subscriptions =
        app_core::payment::list_subscriptions(&db, &payment, user.caller()).await?;
    Ok(Json(
        subscriptions
            .into_iter()
            .map(GetSubscriptionResponse::from)
            .collect(),
    ))
}

/// Stop a subscription at the end of the period already paid.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    post,
    path = "/payment/subscriptions/{id}/cancel",
    tag = TAG,
    params(("id" = String, Path, description = "Subscription ID")),
    responses(
        (status = OK, body = GetSubscriptionResponse, description = "The subscription, set to stop."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "No such subscription for this user."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn cancel_subscription(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    Path(id): Path<String>,
) -> Result<Json<GetSubscriptionResponse>, ApiError> {
    let subscription =
        SubscriptionId::parse(&id).map_err(app_core::error::CoreError::from)?;
    let canceled = app_core::payment::cancel_subscription(
        &db,
        &payment,
        user.caller(),
        &subscription,
    )
    .await?;
    Ok(Json(GetSubscriptionResponse::from(canceled)))
}
