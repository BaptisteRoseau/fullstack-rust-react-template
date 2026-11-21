# Backend integration tests

End-to-end tests of the `backend` binary. They start the real binary against real services in
containers, then talk to it over HTTP like a browser would.

```txt
tests
├── assets/
│   └── realm-export.json   # the Keycloak realm imported into the container
└── e2e/
    ├── main.rs             # the `e2e` test binary: starts the stack, runs the scenarios
    ├── containers.rs       # Postgres, Redis, Keycloak and stripe-mock containers
    ├── backend.rs          # starts the binary and waits for /api/ping
    ├── session.rs          # logs in through the real Keycloak flow
    └── scenarios/          # one file per area, listed in scenarios/mod.rs
```

## What runs

| Service | How |
| --- | --- |
| Postgres | `postgres` testcontainer, the repository migrations applied from `crates/database/migrations` |
| Redis | `redis` testcontainer, used by the backend to remember payment notifications |
| Keycloak | `quay.io/keycloak/keycloak` in dev mode, importing `assets/realm-export.json` |
| stripe-mock | `stripe/stripe-mock`, the same image and tag as the compose manifest |
| Backend | `env!("CARGO_BIN_EXE_backend")`, configured by environment variables, killed on drop |

The S3 container is not started: nothing here uses storage, and the backend only builds its client.

## Conventions

- **A scenario is a plain `async fn(Arc<Stack>)`** listed once in
  [scenarios/mod.rs](e2e/scenarios/mod.rs). Forgetting the list drops the scenario without a
  warning, so add it there.
- **Scenarios share one stack and one user** and run in parallel. Do not assert on state another
  scenario may change, such as the number of customers in the database.
- **Assert on what the backend decides**, such as the 404 for an object of someone else. stripe-mock
  keeps no state, so it cannot tell you what a payment looks like.

## Notes worth knowing before changing anything here

- Keycloak marks its login cookies `Secure`, so `session.rs` echoes them back by hand. A cookie
  store would drop them over plain HTTP and the login would fail with "Restart login cookie not
  found".
- The realm only allows the redirect URL `http://localhost:9999/callback`. Nothing listens there:
  the test reads the `code` off Keycloak's redirect and gives it to the backend itself.
- The Stripe key must be letters and digits after `sk_test_`: stripe-mock refuses an underscore.
- Two scenarios are ignored, `subscriptions_are_listed` and
  `a_subscription_of_someone_else_is_not_found`. The Stripe SDK needs a `plan` field on subscription
  items that stripe-mock does not return, so the backend answers 502. They show as ignored so the
  gap stays visible.
- The backend runs with `NO_PROMETHEUS=true` so two runs cannot fight over port 9100.

## Running

```sh
./scripts/test_e2e.sh
```

Requires a running Docker daemon. The images are pulled on the first run, and Keycloak takes a few
seconds to boot.
