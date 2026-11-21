# Payment integration tests

```txt
tests
├── backends
│   ├── in_memory.rs   # `InMemoryPayments`, no container, runs both suites
│   └── stripe.rs      # the stripe-mock testcontainer fixture, runs the contract suite
└── trait_tests
    ├── mod.rs         # shared helpers
    ├── agent.rs       # `ProviderAgent`, what the trait cannot express
    ├── contract.rs    # what every backend must do
    └── stateful.rs    # what needs the backend to remember earlier calls
```

The suites are written once against `PaymentGateway`. `contract` asserts shapes and rejected
input, so a backend that returns canned data can pass it. `stateful` needs a real memory of
earlier calls and runs on `InMemoryPayments` only.

`ProviderAgent` plays the parts the trait cannot: the browser that enters a card, and the provider
that signs a webhook.

## The stripe-mock fixture

Three things are easy to mistake for ceremony:

- **The image is pinned** to `stripe/stripe-mock:v0.206.0`. It serves the Stripe OpenAPI spec and
  keeps no state, so it only checks request shape and response mapping.
- **The API key must look real**: letters and digits only after `sk_test_`. `stripe-mock` rejects
  underscores.
- **`creates_a_subscription` is ignored.** The SDK requires a `plan` field on subscription items
  that `stripe-mock` does not return, in any version from `v0.200.0` to `v0.206.0`. The trial is
  listed as ignored so the gap stays visible. Run it against a Stripe test account before relying
  on subscriptions.

## Running

```sh
cargo test -p payment --all-features
```

## Skills

- [backend-trait-test](../../../.claude/skills/backend-trait-test/SKILL.md)
- [backend-feature-gating](../../../.claude/skills/backend-feature-gating/SKILL.md)
