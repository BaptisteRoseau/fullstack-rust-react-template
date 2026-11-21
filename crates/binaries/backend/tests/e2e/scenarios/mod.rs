mod general;
mod payment;
mod webhook;

use std::future::Future;
use std::sync::Arc;

use test_trait::{Runtime, Trial};

use crate::Stack;

const IGNORED: [&str; 2] = [
    "subscriptions_are_listed",
    "a_subscription_of_someone_else_is_not_found",
];

type Scenario = fn(Arc<Stack>) -> std::pin::Pin<Box<dyn Future<Output = ()>>>;

macro_rules! scenarios {
    ($($module:ident :: $name:ident),* $(,)?) => {
        &[$((stringify!($name), |stack| Box::pin($module::$name(stack)))),*]
    };
}

pub fn trials(rt: Arc<Runtime>, stack: Arc<Stack>) -> Vec<Trial> {
    let all: &[(&str, Scenario)] = scenarios![
        general::backend_answers_ping,
        general::openapi_lists_the_payment_endpoints,
        general::payment_endpoints_refuse_anonymous_callers,
        payment::card_setup_creates_and_reuses_the_customer,
        payment::cards_come_from_the_provider,
        payment::invoices_are_listed,
        payment::subscriptions_are_listed,
        payment::an_unknown_card_is_not_found,
        payment::an_invoice_of_someone_else_is_not_found,
        payment::a_subscription_of_someone_else_is_not_found,
        payment::hostile_ids_never_reach_the_provider,
        webhook::a_missing_signature_is_refused,
        webhook::a_forged_signature_is_refused,
        webhook::an_old_signature_is_refused,
        webhook::an_oversized_body_is_refused,
        webhook::a_signed_event_is_handled_once,
    ];

    all.iter()
        .map(|(name, scenario)| {
            let rt = Arc::clone(&rt);
            let stack = Arc::clone(&stack);
            let scenario = *scenario;
            Trial::test(*name, move || {
                rt.block_on(scenario(stack));
                Ok(())
            })
            .with_ignored_flag(IGNORED.contains(name))
        })
        .collect()
}
