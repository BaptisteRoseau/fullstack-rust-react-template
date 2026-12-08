---
name: backend-add-api-endpoint
description: Use when adding, changing or removing an HTTP endpoint in the Rust API (backend/api).
---

# Add a backend API endpoint

The `api` crate handles HTTP only: extract input, call `app_core`, serialise the result. **Business
logic goes in [app_core](../../../backend/app_core), never in a handler.** If you are writing domain
rules inside a handler, move them first: Skill(backend-add-core-function).

Conventions for these files are described in
[endpoints/README.md](../../../backend/api/src/endpoints/README.md).

## 1. Create the directory

One directory per endpoint group, under `backend/api/src/endpoints/<name>/`. For a nested path such
as `/user/resources`, join the segments with `__`: `user__resources`.

Copy the three templates in [assets/](./assets) into it, then rename the types:

```bash
cp .claude/skills/backend-add-api-endpoint/assets/{mod.rs,models.rs,endpoints.rs} \
   backend/api/src/endpoints/<name>/
```

## 2. Fill in `models.rs`

First check [endpoints/models/](../../../backend/api/src/endpoints/models) for a shared model of the
same `app_core` model, and apply the three rules of
[endpoints/README.md](../../../backend/api/src/endpoints/README.md#shared-models):

- The body is exactly a shared model: use it, write no struct. `get_api_key` returns
  `ApiKeyMetadata`.
- The body is a shared model plus other data: write the struct and embed the model with
  `#[serde(flatten)]`, as `CreateApiKeyResponse` does. Never copy its fields by hand.
- The body is a subset of a model: write a small struct with only those fields, as
  `PatchMeRequest` does. Never take the whole shared model.

A second view of the same `app_core` model (public vs. private) is a second shared model named
after what it exposes, never one model with optional fields.

Otherwise, write one struct per request body, response body or parameter set, named
`<Method><Resource><"Request"|"Response"|"Params">`.

The derives and the `camelCase` rule are in the template. Every doc comment is published in the
OpenAPI document, so write it for the API consumer, not for yourself.

Put `From<app_core::models::X>` conversions here, so the handler stays free of mapping code. The
domain models live in `app_core::models` and are what `app_core` takes and returns; the upper
layer writes the conversion. Never name a `database::models` row here: if `app_core` returns one,
fix `app_core` first.

```rust
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToResponse, ToSchema};
use uuid::Uuid;

/// Documentation for the response shown in Swagger UI.
#[derive(Debug, Serialize, ToSchema, ToResponse)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetWidgetResponse {
    pub id: Uuid,
    pub name: String,
}

/// Documentation for the request body shown in Swagger UI.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostWidgetRequest {
    pub name: String,
}

/// Query parameters go in a separate struct deriving IntoParams.
#[derive(Debug, Deserialize, ToSchema, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetWidgetParams {
    pub page: Option<u32>,
}
```

Rules:

- All structs derive `Debug` and `ToSchema`.
- Response structs also derive `Serialize` and `ToResponse`.
- Request body structs also derive `Deserialize`.
- Query/path param structs also derive `IntoParams`.
- Always use `#[serde(rename_all = "camelCase")]`.
- Add `From<app_core::models::X>` conversions here. Never import `database::models`.

## 3. Fill in `endpoints.rs`

The template shows a read and a write handler. Keep to its shape:

- Return `Result<Json<T>, ApiError>`, or `Result<(StatusCode, Json<T>), ApiError>` when the status
  varies, such as `201 Created`.
- Take `UserToken` when authentication is required, `Option<UserToken>` when it is optional.
- **Pass the caller to `app_core` and let it refuse**: `app_core::widget::get_widget(&db,
  user.caller(), id)`. Never compare `owner` to `user.caller().id`, nor read a row to decide
  access, in a handler: the MCP tools call the same `app_core` function and would skip that
  check. If the `app_core` function takes no caller yet, add one first. See the rules in
  [backend/api/README.md](../../../backend/api/README.md#rules).
- Let `?` convert a `AppCoreError`: a refusal is `AppCoreError::NotFound`, which answers 404. Do not
  `map_err` it into another variant.
- Never wrap a service in a lock, and never open a transaction in a handler. Services are
  `Arc<dyn Trait>` with `&self` methods: pass the `Arc` from the state to `app_core` as `&db`,
  which opens and ends the transaction. See the rules in
  [database/README.md](../../../backend/database/README.md#rules).
- Map domain errors onto `ApiError` variants. Never leak an internal error to the caller.
- Document every response status you can return, including the failures.
- Always annotate with `#[axum_macros::debug_handler(state = AppState)]`.
- Always annotate with `#[utoipa::path(...)]` — this generates the OpenAPI spec.
- Write a doc comment above the handler; consider it as the user-facing documentation so be concise but exhaustive.
- Return `Result<Json<ResponseType>, ApiError>` for standard JSON, or `Result<(StatusCode, Json<ResponseType>), ApiError>` when the status code varies (e.g. 201 Created).
- Use `State(db): State<Arc<dyn database::DatabasePool>>` to access the database.
- Map domain errors to `ApiError` variants — do not expose internal error details.
- Call `app_core::*` for all business logic. The handler itself should contain no domain logic.

```rust
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;

use super::models::{GetWidgetResponse, PostWidgetRequest};
use crate::{
    app_state::AppState,
    error::{ApiError, ApiErrorResponse},
    models::UserToken, // required: `UserToken`; optional: `Option<UserToken>`
};

/// Get a widget by ID.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    get,
    path = "/widget/{id}",
    params(("id" = Uuid, Path, description = "Widget ID")),
    responses(
        (status = OK, body = GetWidgetResponse, description = "The widget."),
        (status = NOT_FOUND, body = ApiErrorResponse, description = "Widget not found."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
    ),
)]
pub(crate) async fn get_widget(
    user: UserToken,
    State(db): State<Arc<dyn database::DatabasePool>>,
    Path(id): Path<Uuid>,
) -> Result<Json<GetWidgetResponse>, ApiError> {
    let widget = app_core::widget::get_widget(&db, user.caller(), id).await?;
    Ok(Json(GetWidgetResponse::from(widget)))
}

/// Create a new widget.
#[axum_macros::debug_handler(state = AppState)]
#[utoipa::path(
    post,
    path = "/widget",
    request_body = PostWidgetRequest,
    responses(
        (status = CREATED, body = GetWidgetResponse, description = "Widget created."),
        (status = UNAUTHORIZED, body = ApiErrorResponse, description = "Not authenticated."),
    ),
)]
pub(crate) async fn create_widget(
    user: UserToken,
    State(db): State<Arc<dyn database::DatabasePool>>,
    Json(body): Json<PostWidgetRequest>,
) -> Result<(StatusCode, Json<GetWidgetResponse>), ApiError> {
    let widget = app_core::widget::create_widget(&db, user.caller(), body.name)
        .await
        .map_err(|e| ApiError::Unexpected(anyhow::anyhow!("{e}")))?;
    Ok((StatusCode::CREATED, Json(GetWidgetResponse::from(widget))))
}
```

## 4. Register the module

Add it to [endpoints/mod.rs](../../../backend/api/src/endpoints/mod.rs):

```rust
pub(crate) mod widget; // add this line
```

## 5. Register the routes

In [routes/router.rs](../../../backend/api/src/routes/router.rs), import each handler **and** its
`__path_` companion, which utoipa generates, then add it to `api_router`:

```rust
use crate::endpoints::widget::endpoints::{
    __path_create_widget, __path_get_widget, create_widget, get_widget,
};
```

```rust
.routes(routes!(get_widget))
.routes(routes!(create_widget, list_widgets))   // group handlers sharing one path
```

`api_router` is shared by the live server and the offline OpenAPI generator, so registering here is
what puts the endpoint in Swagger UI *and* in the frontend SDK.

## 6. Regenerate the frontend SDK

The endpoint does not exist for the frontend until the generated client is rebuilt — Skill(frontend-api-sdk).

```bash
./scripts/build_frontend_api_sdk.sh
```

## 7. Flag a breaking change

These types are the public API contract. If you **removed**, **renamed** or **changed the type of** a
field or enum key, the commit needs a `BREAKING CHANGES:` footer listing each one, prefixed `API:`.
See Skill(commit-messages).

## Checklist

```bash
./scripts/test_openapi.sh    # the committed SDK matches the router
```

- [ ] The handler calls `app_core` and holds no domain logic.
- [ ] The handler passes `user.caller()` to `app_core` and checks no access itself.
- [ ] Every response status the handler can return is documented in `utoipa::path`.
- [ ] The endpoint appears in Swagger UI at the configured path.
- [ ] No struct re-declares the fields of a shared model in `endpoints/models/`.
