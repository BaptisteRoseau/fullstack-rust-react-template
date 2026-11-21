use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Json, Response},
};
use database::Database;
use payment::PaymentGateway;
use payment::ids::InvoiceId;
use payment::types::Page;
use tokio::sync::RwLock;

use super::models::{GetInvoiceResponse, GetInvoicesParams};
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
    models::UserToken,
};

crate::endpoints::macros::declare_tag!(
    "Payment Invoices",
    "Read and download the invoices of the logged in user."
);

const DEFAULT_PAGE_SIZE: u8 = 10;
const MAX_PAGE_SIZE: u8 = 100;

/// List the invoices of the logged in user, newest first.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/payment/invoices",
    tag = TAG,
    params(GetInvoicesParams),
    responses(
        (status = OK, body = Vec<GetInvoiceResponse>, description = "One page of invoices."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn list_invoices(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    Query(params): Query<GetInvoicesParams>,
) -> Result<Json<Vec<GetInvoiceResponse>>, ApiError> {
    let starting_after = params
        .starting_after
        .map(|cursor| InvoiceId::parse(&cursor).map(|id| id.to_string()))
        .transpose()
        .map_err(app_core::error::CoreError::from)?;
    let page = Page {
        limit: params
            .limit
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE),
        starting_after,
    };
    let invoices =
        app_core::payment::list_invoices(&db, &payment, user.caller(), &page).await?;
    Ok(Json(
        invoices.into_iter().map(GetInvoiceResponse::from).collect(),
    ))
}

/// Download the PDF of one invoice.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/payment/invoices/{id}/pdf",
    tag = TAG,
    params(("id" = String, Path, description = "Invoice ID")),
    responses(
        (status = OK, description = "The invoice as a PDF file.", content_type = "application/pdf"),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "No such invoice for this user, or no PDF yet."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
        (status = BAD_GATEWAY, body = ApiErrorResponse, description = "The payment provider failed."),
    ),
)]
pub(crate) async fn download_invoice_pdf(
    user: UserToken,
    State(db): State<Arc<RwLock<dyn Database>>>,
    State(payment): State<Arc<RwLock<dyn PaymentGateway>>>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let invoice = InvoiceId::parse(&id).map_err(app_core::error::CoreError::from)?;
    let pdf =
        app_core::payment::download_invoice_pdf(&db, &payment, user.caller(), &invoice)
            .await?;
    let disposition = format!("attachment; filename=\"invoice-{invoice}.pdf\"");
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        pdf,
    )
        .into_response())
}
