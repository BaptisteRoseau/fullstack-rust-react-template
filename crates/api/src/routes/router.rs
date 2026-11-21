use super::middlewares::with_middlewares;
use super::openapi::{api_info, openapi};
use crate::{
    app_state::AppState,
    endpoints::{
        api_key::endpoints::{
            __path_create_api_key, __path_delete_api_key, __path_get_api_key,
            __path_list_api_keys, create_api_key, delete_api_key, get_api_key,
            list_api_keys,
        },
        auth::endpoints::{
            __path_callback, __path_login, __path_logout, __path_me, __path_refresh,
            __path_register, __path_update_me, callback, login, logout, me, refresh,
            register, update_me,
        },
        payment_card::endpoints::{
            __path_list_cards, __path_remove_card, __path_set_default_card,
            __path_setup_card, list_cards, remove_card, set_default_card, setup_card,
        },
        payment_invoice::endpoints::{
            __path_download_invoice_pdf, __path_list_invoices, download_invoice_pdf,
            list_invoices,
        },
        payment_subscription::endpoints::{
            __path_cancel_subscription, __path_list_subscriptions, cancel_subscription,
            list_subscriptions,
        },
        payment_webhook::endpoints::{__path_stripe_webhook, stripe_webhook},
        ping::endpoints::{__path_ping, ping},
        storage::endpoints::{
            __path_delete_stored_file, __path_download, __path_upload,
            delete_stored_file, download, upload,
        },
        user::endpoints::{__path_get_user, get_user},
    },
    models::UserToken,
};
use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    middleware::{Next, from_fn_with_state},
    response::Response,
    routing::get,
};
use axum_prometheus::metrics_exporter_prometheus::PrometheusHandle;
use config::Config;
use mcp::{McpState, mcp_routes};
use std::future::ready;
use std::sync::Arc;
use utoipa::openapi::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

const PAYMENT_WEBHOOK_MAX_BYTES: usize = 256 * 1024;

// Bookmark this: https://docs.rs/axum/latest/axum/routing/struct.Router.html

/// Builds the [`OpenApiRouter`] holding every public API route.
///
/// This only assembles the route definitions and their generated schemas, so it
/// can be called without any running service (database, cache, storage, ...).
/// It is the single source of truth shared by [`public_routes`] and [`super::openapi::openapi`].
pub(super) fn api_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::<AppState>::new()
        .routes(routes!(ping))
        .routes(routes!(get_user))
        // Object storage
        .routes(routes!(upload))
        .routes(routes!(download))
        .routes(routes!(delete_stored_file))
        // API Key
        .routes(routes!(create_api_key, list_api_keys))
        .routes(routes!(get_api_key))
        .routes(routes!(delete_api_key))
        // Payment
        .routes(routes!(setup_card))
        .routes(routes!(list_cards))
        .routes(routes!(set_default_card))
        .routes(routes!(remove_card))
        .routes(routes!(list_invoices))
        .routes(routes!(download_invoice_pdf))
        .routes(routes!(list_subscriptions))
        .routes(routes!(cancel_subscription))
        .merge(payment_webhook_routes())
        // Authentication
        .routes(routes!(login))
        .routes(routes!(register))
        .routes(routes!(callback))
        .routes(routes!(refresh))
        .routes(routes!(logout))
        .routes(routes!(me, update_me))
}

/// The payment notification route, with its own small body limit: a notification is a few
/// kilobytes, and nobody is logged in to be held accountable for a larger one.
fn payment_webhook_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::<AppState>::new()
        .routes(routes!(stripe_webhook))
        .layer(DefaultBodyLimit::max(PAYMENT_WEBHOOK_MAX_BYTES))
}

/// Public routes that qre exposed to the world
pub fn public_routes(config: &Config, state: AppState) -> Router {
    let (api_routes, _) = api_router().split_for_parts();
    // The whole API (typed endpoints + auth BFF) lives under `/api`, matching the
    // frontend's `VITE_APP_API_URL`. Swagger and MCP keep their own absolute paths at
    // the root: neither is part of the REST contract the frontend SDK is generated from.
    let routes = Router::new()
        .nest("/api", api_routes)
        .merge(swagger(config, openapi(config)));
    let routes = with_mcp(routes, config, &state);

    with_middlewares(routes, config).with_state(state)
}

/// Mounts the MCP Streamable HTTP endpoint, when it is enabled.
///
/// The `mcp` crate exposes exactly two items — [`McpState`] and [`mcp_routes`] — so its
/// tools, its handler and `rmcp` itself stay invisible from here. This function only
/// decides *where* the endpoint hangs and *who* may reach it.
///
/// Authentication is applied here rather than inside the tools: the endpoint is wrapped
/// in the same [`UserToken`] check the authenticated API endpoints use, so an anonymous
/// caller is turned away before any tool runs. The caller is then stored in the request
/// extensions, where a tool reads it to hand to `app_core`, which runs the access checks.
fn with_mcp(
    routes: Router<AppState>,
    config: &Config,
    state: &AppState,
) -> Router<AppState> {
    let Some(mcp_config) = config.mcp.as_ref() else {
        return routes;
    };

    let mcp_state = McpState::new(Arc::clone(&state.database));
    routes.merge(
        mcp_routes(mcp_config, mcp_state)
            .layer(from_fn_with_state(state.clone(), insert_caller)),
    )
}

/// Refuses anonymous requests and stores the caller for the MCP tools.
async fn insert_caller(user: UserToken, mut request: Request, next: Next) -> Response {
    request.extensions_mut().insert(user.into_caller());
    next.run(request).await
}

/// Swagger UI and OpenAPI routes layer.
fn swagger(config: &Config, openapi: OpenApi) -> SwaggerUi {
    let swagger_config = config.swagger.as_ref().unwrap().clone();
    let swagger_ui_path = swagger_config.swagger_ui_path;
    let openapi_path = swagger_config.openapi_path;
    let mut openapi = openapi;
    openapi.info = api_info();
    SwaggerUi::new(swagger_ui_path).url(openapi_path, openapi)
}

/// Metrics routes that are exposed to Prometheus
pub fn try_metrics_routes(
    path: &str,
    metric_handle: PrometheusHandle,
) -> Result<Router, anyhow::Error> {
    Ok(Router::new().route(path, get(move || ready(metric_handle.render()))))
}
