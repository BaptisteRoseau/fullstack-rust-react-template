//! Runs the database trait suite against the `MockPool` double.
//!
//! The double is what downstream crates' unit tests run on, so it has to satisfy
//! the same contract as `Postgres` — otherwise those tests pass against behaviour
//! no real backend has.

use std::sync::Arc;

use database::testing::MockPool;
use test_trait::{Runtime, TestSuite, Trial};

#[path = "../trait_tests.rs"]
mod trait_tests;

test_trait::test_trait_main!(MockPoolFixture);

struct MockPoolFixture;

impl TestSuite for MockPoolFixture {
    async fn start() -> Self {
        Self
    }

    fn trials(self: Arc<Self>, rt: Arc<Runtime>) -> Vec<Trial> {
        trait_tests::suite::trials(rt, || async { MockPool::default() })
    }
}
