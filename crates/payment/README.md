# Payment

The payment provider interface. One-time payments, subscriptions, saved cards, invoices and
webhooks, behind one trait. See [crates/README.md](../README.md) for the service-crate shape this
crate follows.

Card numbers never reach the backend. The browser sends them to the provider, and this crate only
holds provider tokens and display data (brand, last four digits, expiry). The security rules and
the threat model are in [plans/payment](../../plans/payment/03-security.md).

## Public surface

- [`PaymentGateway`](src/payment.rs) — what `app_core` holds as `Arc<dyn PaymentGateway>`. It is
  the six role traits below, joined.
- [`traits`](src/traits) — `Customers`, `Payments`, `PaymentMethods`, `Subscriptions`, `Invoices`
  and `Webhooks`. A caller that needs one role takes `&dyn Payments`, not the whole gateway.
- [`types`](src/types) — the domain structs and enums. Public enums are `#[non_exhaustive]`.
- [`money::Money`](src/money.rs) — an alias for `rusty_money::Money<'static, iso::Currency>`. There
  is no wrapper struct, so handlers use `rusty_money` directly.
- [`ids`](src/ids.rs) — one typed id per provider object, and `IdempotencyKey`. An id that comes
  from outside, such as a URL path, must go through `parse`: it refuses any character that could
  change the path of a provider request.
- [`error::PaymentError`](src/error.rs) — the crate-wide error enum.

## Directory

```txt
payment/
├── src/
│   ├── backends/
│   │   └── stripe/   # the Stripe backend, behind the `stripe` feature
│   ├── traits/       # one file per role trait
│   ├── types/        # one file per domain
│   └── testing.rs    # InMemoryPayments, behind the `test-utils` feature
└── tests/            # see tests/README.md
```

## Conventions

- **Every mutating method takes an `IdempotencyKey`**, with no default. A retried request then
  cannot charge twice. Use `IdempotencyKey::from_operation` for a business action, such as paying
  order 42.
- **Amounts come from the caller's own price data**, never from a client request. The crate
  checks the currency precision and a ceiling, not who decides the price.
- **`parse_event` takes the raw body**, because the signature covers the exact bytes. Events carry
  ids only: read the current state through the traits.
- **Secrets are `SecretString`** and never reach a log or an error message.

## The Stripe backend

[`Stripe`](src/backends/stripe/client.rs) is built from a `StripeSettings`. It refuses a live key
when `live_mode` is `false`, and the other way round.

It uses `async-stripe`, pinned to an exact release candidate. Stripe has no official Rust SDK, and
the SDK fixes the Stripe API version it sends. Nothing outside `backends/stripe/` names a Stripe
type.

Notes worth knowing before changing anything here:

- `Stripe` does not retry. Every call carries an idempotency key, so the caller can retry with the
  same key.
- The invoice PDF is fetched only from an `https` host ending in `.stripe.com`, and only up to
  10 MiB.
- `Stripe::new` installs `ring` as the process-wide `rustls` provider when none is set. A binary
  that links `sqlx` and the Prometheus exporter has two providers, and `rustls` then panics at the
  first TLS client.
- Empty metadata is not sent. Stripe accepts it, but `stripe-mock` rejects it.

The webhook secret is optional. Without it `parse_event` answers `PaymentError::Config` to every
event: an empty HMAC key would otherwise accept any forged one.

`api` and `backend` use it: `backend` builds a `Stripe` from the `config` crate's Stripe settings
and `api` serves it. See [crates/api](../api/README.md#payment-endpoints).

## Running

```sh
cargo test -p payment --all-features
```

`--all-features` is required: a test binary behind `required-features` is skipped without it, and
cargo says nothing. The `stripe` binary needs a running Docker daemon.

## Skills

- [backend-trait-test](../../.claude/skills/backend-trait-test/SKILL.md)
- [backend-feature-gating](../../.claude/skills/backend-feature-gating/SKILL.md)
- [backend-unit-test-location](../../.claude/skills/backend-unit-test-location/SKILL.md)
