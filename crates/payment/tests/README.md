# Payment integration tests

```txt
tests/
├── backends/
│   └── <provider>.rs   # one fixture and test binary per backend
└── trait_tests/
    └── mod.rs          # the suites every backend runs, and `ProviderAgent`
```

There are two suites:

- `suite` asserts what a backend refuses **before** it calls its provider, so it runs offline
  against a closed port. Every backend runs it.
- `calls` makes real calls and only asserts that they succeed. It needs a server that answers,
  so only `stripe` runs it.

**A passing offline run says nothing about the requests a backend sends.**

`ProviderAgent` signs a notification the way the provider would. A forged one must hold the text
`SIGNED`, which the tampering trial changes.

## Ignored trials

- `mollie` and `paypal` ignore the two forged-notification trials: Mollie signs nothing, and
  PayPal verifies on its own server.
- `stripe` ignores `cancels_a_subscription`: the SDK requires a `plan` field on subscription items
  that `stripe-mock` does not return. Check it against a Stripe test account.

## The stripe-mock fixture

- **The image is pinned** to `stripe/stripe-mock:v0.206.0`. It keeps no state, so it only checks
  request shape and response mapping.
- **The API key must look real**: letters and digits only after `sk_test_`.

## Running

```sh
cargo test -p payment --all-features
```

## Skills

- [backend-trait-test](../../../.claude/skills/backend-trait-test/SKILL.md)
- [backend-feature-gating](../../../.claude/skills/backend-feature-gating/SKILL.md)
