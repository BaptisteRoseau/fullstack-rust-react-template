---
name: backend-add-core-function
description: Use when adding or changing a business rule, a domain model or a function in backend/app_core, or when an endpoint or MCP tool needs logic that does not exist yet.
---

# Add an app_core function

`api` handlers and `mcp` tools both call the same `app_core` function. Every rule the function
skips — an access check, a model conversion — is skipped by every entry point at
once, and the compiler does not notice.

Read [backend/app_core/README.md](../../../backend/app_core/README.md) first for the models and the
access checks, and [backend/README.md](../../../backend/README.md) for the layer rule.

```txt
api / mcp models  --From<app_core::models::X>-->  protocol contract
        ^
app_core::models  --TryFrom<database row>, From<X> for database input-->  database
```

## 1. Pick the domain module

Add the function to the module of its domain concept: [user.rs](../../../backend/app_core/src/user.rs),
[api_key.rs](../../../backend/app_core/src/api_key.rs). A module is a set of free functions, never a
struct with methods. For a new concept, create `src/<domain>.rs`, declare it `pub mod <domain>;`
in [lib.rs](../../../backend/app_core/src/lib.rs), and add it to the `Public surface` list of the
README.

## 2. Write the models first

Inputs and outputs are `app_core::models` structs, never `database::models` rows. Add one file per
struct under [src/models](../../../backend/app_core/src/models) and re-export it from `mod.rs`.
[models/user.rs](../../../backend/app_core/src/models/user.rs) is the reference to copy.

- The model converts **from** the row it is read from. Use `TryFrom` when a column needs parsing,
  such as the `permissions` JSON:

    ```rust
    impl TryFrom<database::models::User> for User {
        type Error = AppCoreError;

        fn try_from(row: database::models::User) -> Result<Self, Self::Error> { ... }
    }
    ```

- An input model converts **into** the database input it is written as:
  `impl From<UserUpdate> for database::models::UserPatch`. See
  [models/user_update.rs](../../../backend/app_core/src/models/user_update.rs).
- Never call `build_patch` or a patch's `execute`: they are private to `database`. Fill the
  `<Struct>Patch` fields and pass the patch to a `WriteTransaction`.
- Never write the conversion to an `api` or `mcp` model here. The upper layer writes
  `From<app_core::models::X>` in its own `models.rs`: an inner layer never knows the outer one.

## 3. Write the function

Copy the shape of `get_api_key` in [api_key.rs](../../../backend/app_core/src/api_key.rs):

```rust
/// Reads one key. A key the caller does not own answers `NotFound`.
pub async fn get_api_key(
    db: &Arc<dyn DatabasePool>,
    caller: &Caller,
    id: Uuid,
) -> Result<ApiKey, AppCoreError> {
    let tx = db.read().await?;
    let (api_key, _hash) = read_owned_key(&*tx, caller, id).await?;
    tx.commit().await?;
    Ok(api_key)
}
```

- Take the database as `&Arc<dyn DatabasePool>`, and every other service as `&Arc<dyn Trait>`:
  never an owned `Arc`, never a concrete backend such as `Postgres`, never wrapped in a lock.
- Open one transaction per call: `read()` unless the function writes, `write()` when it does.
  End it with `commit()` on success. An early `?` is fine, the dropped transaction rolls back;
  never commit after a failed step.
- Put shared steps in a private helper taking `&dyn DatabaseReadOnly` or `&dyn DatabaseReadWrite`
  (`read_owned_key`). Never call another public function: it would open a second transaction.
- Call no other service (Keycloak, cache, storage) while the transaction is open. Commit first,
  as `delete_api_key` does before `forget_api_key`.
- Return `Result<_, AppCoreError>`, never `Box<AppCoreError>`. Map a database error with
  `AppCoreError::from_database(*error)` so a missing row stays `NotFound`.

Read the transaction rules in [database/README.md](../../../backend/database/README.md#rules)
before writing a function that writes.

## 4. Check access in the function

A function reading or changing stored data on behalf of someone takes `caller: &Caller` from
`authenticator` and checks access itself, with `ensure_owner` from
[access.rs](../../../backend/app_core/src/access.rs) or a new check written there.

- A refusal answers `AppCoreError::NotFound`, the same as a missing object, so a caller cannot learn
  that someone else's object exists.
- Read the row, check, then act: `delete_api_key` reads the key, checks its owner, and only then
  deletes it.
- `register` is the documented exception: it writes the identity the provider just verified, so
  it has no caller.

Never leave the check to the handler or the tool: the other entry point would skip it.

## 5. Test it

Write the tests under [backend/app_core/tests](../../../backend/app_core/tests), through the public
functions, on the in-memory `MockPool` from `database::testing`; read what a test left behind
with `pool.tables()`.
[tests/access.rs](../../../backend/app_core/tests/access.rs) holds the access checks: add an
"allows the owner" and a "hides other users" test for each new function taking a caller. Other
behaviour goes in a file named after the module, such as
[tests/user.rs](../../../backend/app_core/tests/user.rs).

A test that needs a private item is a unit test: Skill(backend-unit-test-location).

## 6. Call it from the protocol layers

Add the endpoint with Skill(backend-add-api-endpoint) and the tool with Skill(backend-add-mcp-tool).
Both pass the caller and the `Arc` along, and convert the returned model in their own `models.rs`.

## Checklist

```bash
.claude/skills/backend-add-core-function/scripts/check_core_function.sh
cargo test -p app_core --all-features
./scripts/test_lint_backend.sh
```

- [ ] Every function acting for someone takes `&Caller` and refuses with `NotFound`.
- [ ] Each public function opens one transaction and ends it before any other service call.
- [ ] Each new model converts from the database row, and the protocol layers convert from it.
