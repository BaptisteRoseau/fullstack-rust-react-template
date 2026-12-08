# Database

Here lies the database interaction layer of our backend.

It uses [`sqlx`](https://docs.rs/crate/sqlx/latest) for queries and
[`sqlx-cli`](https://docs.rs/crate/sqlx-cli/latest) for migrations.

Migrations live in [migrations](./migrations/), numbered and applied in order. Each one is a
reversible pair: a `.up.sql` and a `.down.sql`. A committed migration is never edited.

## Conventions

### Field naming

Every table's primary key is the `id` field as follows:

```sql
id UUID UNIQUE NOT NULL DEFAULT uuidv7(),
-- ...
PRIMARY KEY(id),
```

### Created At & Updated At

By default, every table has the following fields that are added through a trigger upon table creation:

```sql
created_at TIMESTAMP WITH TIME ZONE DEFAULT now() NOT NULL,
updated_at TIMESTAMP WITH TIME ZONE DEFAULT now() NOT NULL,
```

Those fields are updated by default by Postgres so don't bother setting them manually.

### Transactions

Every query runs inside a transaction, and the types make it so:

| Type | What it is |
| --- | --- |
| `DatabasePool` | The entry point. `read()` opens a read-only transaction, `write()` a read-write one. It runs no query itself. |
| `ReadTransaction` | Offers the `DatabaseReadOnly` queries, then `commit()` or `rollback()`. |
| `WriteTransaction` | Offers the `DatabaseReadWrite` queries, then `commit()` or `rollback()`. |
| `DatabaseReadOnly` | Every `*Read` entity trait: `DatabaseUserRead + DatabaseApiKeyRead`. |
| `DatabaseReadWrite` | `DatabaseReadOnly` plus every `*Write` entity trait. |

Each entity has a read half and a write half, one file per entity under
[`src/database/`](./src/database/): `DatabaseUserRead` / `DatabaseUserWrite`,
`DatabaseApiKeyRead` / `DatabaseApiKeyWrite`. `DatabaseReadOnly` and `DatabaseReadWrite` have
blanket impls, so a transaction type implementing the entity traits gets them for free.

Nothing commits or rolls back on its own. A transaction dropped without `commit()` or
`rollback()` is rolled back: sqlx does it for Postgres, and the mock discards the pending writes.
The transaction traits are `#[must_use]`, so an unused `read()` or `write()` result warns.

Upper layers hold the pool as `Arc<dyn DatabasePool>`. Code that runs inside a transaction
takes `&dyn DatabaseReadOnly` or `&dyn DatabaseReadWrite`.

### Backends

- [Postgres](./src/backends/postgres/) implements only `DatabasePool`. `read()` runs
  `BEGIN READ ONLY`, so Postgres refuses a write sent through it; `write()` runs `BEGIN`.
  `PgReadTransaction` and `PgWriteTransaction` each own one `sqlx::Transaction`. Each SQL query
  is written once in [queries.rs](./src/backends/postgres/queries.rs) and shared by both.
- [MockPool](./src/testing.rs), behind the `test-utils` feature, is the in-memory double. A write
  transaction applies its pending writes to the shared tables on `commit()`.

### CRUD executors

The `#[derive(Crud)]` helpers of [database_crud_derive](../database_crud_derive) run through two
traits of [crud.rs](./src/crud.rs):

- `CrudReadExecutor`: the generated `read_by_*` functions take it. Both transaction types
  implement it.
- `CrudWriteExecutor`: `create`, `delete` and the patch `execute` take it. Only the write
  transaction implements it, so a CRUD write in a read transaction does not compile.

### Generate Models

The [`generated_models.rs`](./src/generated_models.rs) file is generated using `sql-gen`. It contains structures used to convert data from Postgres to Rust and vice-versa.

DO NOT manually modify this file. If you need to create other models use [./src/models.rs](./src/models.rs).

To generate it, run or read the script [build_database_rust_models.sh](../../scripts/build_database_rust_models.sh).

## Rules

- Using `app_core` or `api` crates is forbidden here.

The type system cannot check the rules below. A reviewer checks them.

1. A method goes in a `*Read` entity trait only if it never writes. The compiler does not check
   where a method is declared. Postgres `READ ONLY` and the suite catch a write only when the
   method runs inside `read()`.
2. Raw SQL in a read method (outside the CRUD helpers) is not type-checked for writes. Only the
   CRUD read/write executor split is.
3. Open `read()` unless the function writes. Open `write()` only when it writes.
4. End every transaction with an explicit `commit()` on success, or `rollback()`. An early `?`
   return is allowed: the dropped transaction is rolled back. Never commit after a failed step.
5. `#[must_use]` only warns. Binding a transaction to `_` or to an unused name silences it.
6. Do no external I/O (HTTP, Keycloak, cache, storage, mail) and no long computation between
   opening a transaction and ending it. A transaction holds a pool connection until it ends.
7. Never store a transaction in a struct, a state, a static or a cache, and never move it into
   another task (`tokio::spawn`). A transaction lives inside one function call.
8. Only public `app_core` functions open a transaction, one per call. Helpers take
   `&dyn DatabaseReadOnly` or `&dyn DatabaseReadWrite` and never open their own. A public
   function never calls another public function that opens its own transaction: extract a
   helper instead.
9. Write each SQL query once, and share it between the read and the write transaction types of
   a backend.
10. Every new trait method gets a test in the shared suite, run against every backend. Test a
    read method inside `read()`.

## Skills

- [backend-database-migration](../../.claude/skills/backend-database-migration/SKILL.md)
- [backend-trait-test](../../.claude/skills/backend-trait-test/SKILL.md)
- [backend-feature-gating](../../.claude/skills/backend-feature-gating/SKILL.md)
