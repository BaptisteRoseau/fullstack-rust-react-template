//! Runs the real `backend` binary against Postgres, Redis, Keycloak and stripe-mock containers.

mod backend;
mod containers;
mod scenarios;
mod session;

use std::sync::Arc;

use test_trait::{Runtime, TestSuite, Trial};

test_trait::test_trait_main!(Stack);

struct Stack {
    containers: containers::Containers,
    backend: backend::Backend,
}

impl TestSuite for Stack {
    async fn start() -> Self {
        let containers = containers::Containers::start().await;
        let backend = backend::Backend::start(&containers).await;
        Self {
            containers,
            backend,
        }
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        scenarios::trials(rt, self)
    }
}
