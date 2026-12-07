# Endpoints

The HTTP handlers. Each endpoint group is one directory holding the handlers and the types they
send and receive.

A handler extracts input, calls [app_core](../../../app_core), and serialises the result. Business
logic never lives here.

## Organization

```txt
<name>/
├── models.rs     # request and response types
├── endpoints.rs  # the handler functions
└── mod.rs        # only `pub mod endpoints;` and `pub mod models;`
```

Nested paths join their segments with `__`. CRUD endpoints for `/user/resources` live in
`user__resources/`.

The API models shared by several endpoints live in [models/](./models), one file per struct,
with a `mod.rs` holding only `mod` and `pub(crate) use` lines:

```txt
models/
├── api_key_metadata.rs  # ApiKeyMetadata: an API key without its secret
└── user_profile.rs      # UserProfile: a user's complete, private profile
```

## Models

### Shared models

A shared model is the API view of one `app_core` model, named after what it exposes:
`ApiKeyMetadata`, `UserProfile`. It converts `From<app_core::models::X>` in its own file. Three
rules decide when an endpoint uses one:

1. An endpoint that takes or returns exactly a shared model uses it directly, with no
   `<Method><Resource>…` wrapper: `GET /api-key/{id}` returns `ApiKeyMetadata`.
2. An endpoint that sends a shared model together with other data keeps its own struct, and that
   struct embeds the model with `#[serde(flatten)]` instead of copying its fields:
   `CreateApiKeyResponse` is `ApiKeyMetadata` plus `key`.
3. An endpoint that needs only some of the fields keeps a small struct of its own, such as
   `PatchMeRequest` (first and last name only). Never use a whole shared model for a subset.

When two views of the same `app_core` model are needed, for example a public user and the
private profile only its owner reads, write two shared models named after what each exposes. Do
not write one model with optional fields.

Each shared model is one schema in the OpenAPI document, so fewer models make a clearer API.

### Endpoint models

Named `<Method><Resource><"Request" | "Response" | "Params">`. For `GET /user/{uuid}` the response
type is `GetUserResponse`; a path-only endpoint needs no params type.

Every model derives `Debug` and `#[serde(rename_all = "camelCase")]`, plus:

| Kind | Additional derives |
| --- | --- |
| Response | `Serialize`, `ToSchema`, `ToResponse` |
| Request body | `Deserialize`, `ToSchema` |
| Query or path parameters | `Deserialize`, `ToSchema`, `IntoParams` |

Conversions from `app_core::models` are implemented here as `From<T>`, so handlers stay free of
mapping code. A model here never names a `database::models` row: `app_core` returns its own
models, and this layer converts from them.

## Handlers

Each handler carries a `#[utoipa::path(...)]` attribute declaring its method, path and every
response it can return. That attribute is the source of the OpenAPI document, which in turn
generates the frontend SDK — so an undocumented response is a response the frontend cannot see.

The doc comment above a handler is published as user-facing API documentation.

Handlers return `Result<Json<T>, ApiError>`, or `Result<(StatusCode, Json<T>), ApiError>` when the
status code varies.

## API contract

These types are the end-user API contract. **Removing**, **renaming** or **changing the type of** a
field or enum key is a breaking change, and the commit must carry a `BREAKING CHANGES:` footer
listing each one, prefixed with `API:`.

## Skills

- [backend-add-api-endpoint](../../../../.claude/skills/backend-add-api-endpoint/SKILL.md)
- [frontend-api-sdk](../../../../.claude/skills/frontend-api-sdk/SKILL.md)
- [commit-messages](../../../../.claude/skills/commit-messages/SKILL.md)
