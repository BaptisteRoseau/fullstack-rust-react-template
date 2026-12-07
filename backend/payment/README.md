# Payment

The payment provider interface: hosted checkout, notifications, refunds, saved cards, past payments
and monthly subscriptions. See [backend/README.md](../README.md) for the service-crate shape this
crate follows.

**No binary uses it yet.** The crate explores how small the trait can be while fitting many
providers. Card numbers never reach the application: the buyer types them on the provider's page.

## Public surface

- [`PaymentProvider`](src/payment.rs) — the trait every provider implements.
- [`Subscriptions`](src/subscriptions.rs) — start, read and cancel a monthly subscription.
  `PaymentProvider::subscriptions` answers `None` when the provider has none.
- [`types`](src/types) — what goes in and out of it. `PaymentRecord` is what an application stores.
- [`money::Money`](src/money.rs) — an alias for `rusty_money::Money<'static, iso::Currency>`.
- [`ids`](src/ids.rs) — one typed id per provider object. An id from outside goes through `parse`,
  which refuses any character that could change the path of a provider request.
- [`error::PaymentError`](src/error.rs) — the crate-wide error enum.
- [`backends`](src/backends) — one directory per provider, each behind a feature of the same name.

## Directory

```txt
payment/
├── src/
│   ├── backends/
│   │   └── <provider>/
│   │       ├── client.rs         # settings and authentication
│   │       ├── provider.rs       # the `PaymentProvider` implementation
│   │       ├── subscriptions.rs  # the `Subscriptions` implementation, when there is one
│   │       └── notifications.rs  # verifies and reads what the provider sends
│   ├── support/                  # what backends share: amounts, ids, HTTP errors, signatures
│   ├── types/                    # one file per domain
│   ├── payment.rs                # the `PaymentProvider` trait
│   └── subscriptions.rs          # the `Subscriptions` trait
└── tests/                        # see tests/README.md
```

## Conventions

- **An operation a provider cannot do answers `PaymentError::Unsupported`.** Never fake a result.
- **The caller stores the history**, from `Notification` events. `get_payment` is for checking a
  record again; `list_payments` does not work on every provider.
- **The application decides who has access.** Save the paid period from each renewal, and use
  `get_subscription` to check it: some providers plan no next date once a subscription stops.
- **A renewal is a `Payment` event with a `subscription`.** On SystemPay every renewal has the same
  payment id, so key stored payments on the id **and** the date.
- **The caller claims a notification body once** before `handle_notification`. Providers send it
  again, and the call may capture money or start a subscription. SystemPay cannot detect the
  repeat and **would start a second subscription**.
- **A `CustomerId` comes from a `Checkout` or an event.** The application stores it and passes it
  back, as providers create it at different moments.
- **Check the owner first.** `remove_card`, `refund`, `get_subscription` and `cancel_subscription`
  act on any id of the account.
- **Secrets are `SecretString`** and never reach a log or an error message.

## What each provider can do

| Operation | Stripe | PayPal | Adyen | Mollie | Paddle | SystemPay |
| --- | --- | --- | --- | --- | --- | --- |
| One-time checkout | yes | yes | yes | yes | needs own page | yes |
| Start a subscription | yes | needs a plan | no | yes | needs own page | yes |
| `get_subscription` | yes | yes | no | yes | yes | no status |
| `get_payment` | yes | yes | no | yes | yes | yes |
| `refund` | yes | yes | amount required | yes | reviewed first | yes |
| `cancel_subscription` | yes | yes | no | yes | yes | yes |
| `list_cards`, `remove_card` | yes | yes | yes | yes | yes | yes |
| `list_payments` | yes | no | no | yes | yes | no |
| Safe retry of a refund | yes | yes | yes | yes | no | no |

Support in this table means the backend implements it. Only Stripe ran against a server, and that
server was a mock. **No other provider call has been run.**

## Notes per provider

- **Stripe** uses `async-stripe`, pinned to one release candidate. A payment does not name its
  subscription, so a notification and `get_payment` ask for the invoice it paid, which is one more
  call. `list_payments` skips that call and leaves `subscription` empty.
- **PayPal** takes the money when `CHECKOUT.ORDER.APPROVED` is handled. Without that notification
  nothing is paid. Verifying a notification calls PayPal. Renewals arrive as the older "sale"
  object, which `get_payment` and `refund` may not accept. Cards appear only if PayPal vaulting is
  enabled, which no checkout here asks for.
- **Adyen** has no subscription: a monthly offer needs the application to charge a stored card on
  its own schedule. The endpoint must answer `[accepted]`.
- **Mollie** notifications are unsigned and only name a payment, so the backend reads it back. The
  first payment of a subscription starts the renewals.
- **Paddle** has no page of its own: its "default payment link" is a page of the application that
  loads Paddle's script, and `return_url` is ignored.
- **SystemPay** signs the notification inside the form body. The subscription is created when the
  first payment is notified. It reports no subscription status, so a failing renewal reads as
  active. Its error codes come from Lyra's plugins, not from the reference.

The API references are the `api-<provider>` skills; Stripe's is its SDK documentation.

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
- [api-adyen](../../.claude/skills/api-adyen/SKILL.md)
- [api-mollie](../../.claude/skills/api-mollie/SKILL.md)
- [api-paddle](../../.claude/skills/api-paddle/SKILL.md)
- [api-paypal](../../.claude/skills/api-paypal/SKILL.md)
- [api-systempay](../../.claude/skills/api-systempay/SKILL.md)
