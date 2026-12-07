//! The collector awaits every test, so a blocking one cannot be collected.
use test_trait_derive::{test_trait, test_trait_suite};

trait Subject {}

#[test_trait_suite]
mod suite {
    use super::*;

    #[test_trait]
    fn blocking(subject: &impl Subject) {
        let _ = subject;
    }
}

fn main() {}
