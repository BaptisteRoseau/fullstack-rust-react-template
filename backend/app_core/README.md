# App Core

The business logic layer. This is the only crate allowed to hold domain rules: given the
data, what is the right thing to do.

See [backend/README.md](../README.md) for the layer rule: `app_core` may use `database`,
but never `api`. Its functions take `&Arc<dyn DatabasePool>`, never a concrete backend, so `api`
handlers can call them without knowing which backend is live.

Each public function opens one transaction, `read()` or `write()`, and ends it with `commit()`
or `rollback()`. A private helper takes the open transaction as `&dyn DatabaseReadOnly` or
`&dyn DatabaseReadWrite` and never opens one. No external call (Keycloak, cache, storage) runs
while a transaction is open: `delete_api_key` commits before it asks the `Authenticator` to
forget the key. The full list of rules is in [database/README.md](../database/README.md#rules).

Services are shared as `Arc<dyn Trait>` with `&self` methods, so no function locks one. See
the service crate layout in [backend/README.md](../README.md).

## Public surface

One module per domain concept, each a set of free functions rather than a struct:

- [`user`](src/user.rs) — `register`, `read_profile`, `update_profile` and the
  `create_user` / `update_user` / `get_user` / `delete_user` family.
- [`api_key`](src/api_key.rs) — `list_api_keys`, `create_api_key`, `get_api_key`,
  `delete_api_key`. A raw key is generated, hashed with SHA-256, and only the hash reaches
  [database](../database); `create_api_key` retries key generation on a hash collision.
  `delete_api_key` also asks the `Authenticator` to forget the key's cached validation,
  after the row is gone. A validation that read the row just before the delete can still
  cache it afterwards, for at most 300s.
- [`error::AppCoreError`](src/error.rs) — the crate-wide error enum. See the error convention
  in [backend/README.md](../README.md).
- [`models`](src/models) — the domain models: `User`, `NewUser`, `UserUpdate`, `ApiKey`,
  `UserInvoiceInfo`. See [Models](#models).

## Models

The structs under [src/models](src/models) are the inputs and outputs of every public function.
A function never takes or returns a `database::models` row, so a column renamed by a migration
stops at this crate instead of changing the API and MCP contracts.

Each model converts itself from the `database` row it is read from (`TryFrom<database::models::User>
for User`), and into the `database` input it is written as (`From<UserUpdate> for UserPatch`). The
upper layers, [api](../api) and [mcp](../mcp), write their own `From<app_core::models::X>`. A
model is plain data: no I/O, no trait of its own.

One file per struct, named after it in snake_case. `mod.rs` only declares and re-exports them.

## Access checks

Every function reading or changing stored data on behalf of someone takes the caller as
`&authenticator::Caller` and checks access itself, through
[`AccessControl::has_access`](../rbac/src/access_control.rs). The protocol crates, [api](../api)
and [mcp](../mcp), only pass the caller along, so a new entry point cannot forget a check.

A refusal answers `AppCoreError::NotFound`, the same as a missing object, so a caller cannot
learn that someone else's object exists. The ownership check lives in
[access.rs](src/access.rs).

`register` takes no caller: it writes the identity the provider just verified at login.

## Directory

```txt
app_core/
├── src/
│   ├── access.rs    # the access checks shared by every domain module
│   ├── api_key.rs   # API key issuing, listing, reading and deleting
│   ├── user.rs      # user registration and profile updates
│   ├── models/      # domain models and their conversions from and into database rows
│   ├── error.rs     # AppCoreError
│   └── lib.rs
├── tests/           # access checks, run against the in-memory database
└── Cargo.toml
```

## Skills

- [backend-add-core-function](../../.claude/skills/backend-add-core-function/SKILL.md)
- [backend-add-api-endpoint](../../.claude/skills/backend-add-api-endpoint/SKILL.md)
- [backend-add-mcp-tool](../../.claude/skills/backend-add-mcp-tool/SKILL.md)
