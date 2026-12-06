# Payment integration tests

```txt
tests/
├── backends/
│   └── <provider>.rs   # one fixture and test binary per backend
└── trait_tests/
    └── mod.rs          # the suites every backend runs, and `ProviderAgent`
```

A backend runs the suites that match what it offers:

| Suite | Asserts | Run by |
| --- | --- | --- |
| `suite` | what is refused **before** calling the provider, offline | every backend |
| `subscription_refusals` | the same, for `Subscriptions` | every backend that has them |
| `no_subscriptions` | `subscriptions()` is `None` | `adyen` |
| `calls` | that real calls succeed, against a server | `stripe` |

**A passing offline run says nothing about the requests a backend sends.**

`ProviderAgent` signs a notification the way the provider would. A forged one must hold the text
`SIGNED`, which the tampering trial changes.

## Ignored trials

- `mollie` and `paypal` ignore the two forged-notification trials: Mollie signs nothing, and
  PayPal verifies on its own server.
- `stripe` ignores `reads_a_subscription` and `cancels_a_subscription`: the SDK requires a `plan`
  field on subscription items that `stripe-mock` does not return. Check them against a Stripe test
  account.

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
