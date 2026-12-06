//! The `PaymentProvider` trait suite. [`suite`] asserts what a backend must refuse before it
//! calls its provider, so it runs offline. [`calls`] needs a server that answers.

use std::collections::BTreeMap;

use payment::ids::{CustomerId, PaymentId, PaymentMethodId, SubscriptionId};
use payment::money::{Money, iso};
use payment::types::Page;
use payment::types::SubscriptionRequest;
use payment::types::{Buyer, CheckoutRequest, ProviderEvent, RawNotification};
use payment::{PaymentError, PaymentProvider, Subscriptions};
use test_trait::{test_trait, test_trait_suite};
use uuid::Uuid;

/// Signs notifications the way the provider would.
pub trait ProviderAgent: Send + Sync {
    /// A signed notification of a kind the backend does not handle, when it can be forged.
    fn unhandled_notification(&self) -> Option<(BTreeMap<String, String>, Vec<u8>)>;
}

#[test_trait_suite]
pub mod suite {
    use super::*;

    #[test_trait]
    async fn names_itself(provider: &impl PaymentProvider) {
        let name = provider.name();
        assert!(!name.is_empty(), "expected a name, got {name:?}");
    }

    #[test_trait]
    async fn refuses_a_free_checkout(provider: &impl PaymentProvider) {
        let result = provider.start_checkout(&checkout(0)).await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_a_checkout_above_the_maximum(provider: &impl PaymentProvider) {
        let result = provider.start_checkout(&checkout(i64::MAX / 1000)).await;
        assert!(
            matches!(result, Err(PaymentError::AmountTooLarge)),
            "expected AmountTooLarge, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_a_zero_refund(provider: &impl PaymentProvider) {
        let zero = Money::from_minor(0, iso::EUR);
        let result = provider
            .refund(&PaymentId::new("payment"), Some(&zero), Uuid::new_v4())
            .await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_a_payment_id_that_changes_the_path(provider: &impl PaymentProvider) {
        let result = provider.get_payment(&PaymentId::new("../customers")).await;
        assert!(
            matches!(
                result,
                Err(PaymentError::NotFound(_) | PaymentError::Unsupported(_))
            ),
            "expected a refusal, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_a_card_id_that_changes_the_path(provider: &impl PaymentProvider) {
        let result = provider
            .remove_card(
                &CustomerId::new("../customers"),
                &PaymentMethodId::new("../cards"),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::NotFound(_))),
            "expected NotFound, got {result:?}"
        );
    }

    #[test_trait]
    async fn lists_payments_or_says_it_cannot(provider: &impl PaymentProvider) {
        let result = provider
            .list_payments(&CustomerId::new("customer"), &Page::default())
            .await;
        assert!(
            matches!(
                result,
                Ok(_) | Err(PaymentError::Unavailable | PaymentError::Unsupported(_))
            ),
            "expected a call or a refusal, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_an_unsigned_notification(provider: &impl PaymentProvider) {
        let headers = BTreeMap::new();
        let result = provider
            .handle_notification(&RawNotification {
                headers: &headers,
                body: b"{}",
            })
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidSignature)),
            "expected InvalidSignature, got {result:?}"
        );
    }

    #[test_trait]
    async fn accepts_a_signed_notification_it_does_not_handle(
        provider: &impl PaymentProvider,
        agent: &impl ProviderAgent,
    ) {
        let (headers, body) = agent
            .unhandled_notification()
            .expect("this backend cannot be sent a forged notification");
        let result = provider
            .handle_notification(&RawNotification {
                headers: &headers,
                body: &body,
            })
            .await;
        assert!(
            matches!(&result, Ok(notification) if matches!(notification.events.as_slice(), [ProviderEvent::Ignored { .. }])),
            "expected one Ignored event, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_a_tampered_notification(
        provider: &impl PaymentProvider,
        agent: &impl ProviderAgent,
    ) {
        let (headers, mut body) = agent
            .unhandled_notification()
            .expect("this backend cannot be sent a forged notification");
        let signed = body.windows(6).position(|window| window == b"SIGNED");
        let position = signed.expect("the notification should hold SIGNED text");
        body[position] = b'X';
        let result = provider
            .handle_notification(&RawNotification {
                headers: &headers,
                body: &body,
            })
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidSignature)),
            "expected InvalidSignature, got {result:?}"
        );
    }
}

/// What a provider with recurring payments refuses before calling it.
#[allow(dead_code)]
#[test_trait_suite]
pub mod subscription_refusals {
    use super::*;

    #[test_trait]
    async fn refuses_a_free_subscription(provider: &impl PaymentProvider) {
        let result = subscriptions_of(provider)
            .start_subscription(&subscription(0))
            .await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_a_subscription_above_the_maximum(provider: &impl PaymentProvider) {
        let result = subscriptions_of(provider)
            .start_subscription(&subscription(i64::MAX / 1000))
            .await;
        assert!(
            matches!(result, Err(PaymentError::AmountTooLarge)),
            "expected AmountTooLarge, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_to_read_a_subscription_through_another_path(
        provider: &impl PaymentProvider,
    ) {
        let result = subscriptions_of(provider)
            .get_subscription(&SubscriptionId::new("../customers"))
            .await;
        assert!(
            matches!(result, Err(PaymentError::NotFound(_))),
            "expected NotFound, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_to_cancel_a_subscription_through_another_path(
        provider: &impl PaymentProvider,
    ) {
        let result = subscriptions_of(provider)
            .cancel_subscription(&SubscriptionId::new("../customers"))
            .await;
        assert!(
            matches!(result, Err(PaymentError::NotFound(_))),
            "expected NotFound, got {result:?}"
        );
    }
}

/// For a provider without recurring payments.
#[allow(dead_code)]
#[test_trait_suite]
pub mod no_subscriptions {
    use super::*;

    #[test_trait]
    async fn offers_no_subscriptions(provider: &impl PaymentProvider) {
        assert!(
            provider.subscriptions().is_none(),
            "{} should offer no subscriptions",
            provider.name()
        );
    }
}

/// Calls a mock server, which keeps no state: only the success of each call is asserted.
#[allow(dead_code)]
#[test_trait_suite]
pub mod calls {
    use super::*;

    #[test_trait]
    async fn starts_a_one_time_checkout(provider: &impl PaymentProvider) {
        let result = provider.start_checkout(&checkout(900)).await;
        assert!(result.is_ok(), "start_checkout failed: {result:?}");
    }

    #[test_trait]
    async fn starts_a_subscription(provider: &impl PaymentProvider) {
        let result = subscriptions_of(provider)
            .start_subscription(&subscription(900))
            .await;
        assert!(result.is_ok(), "start_subscription failed: {result:?}");
    }

    #[test_trait]
    async fn reads_a_subscription(provider: &impl PaymentProvider) {
        let result = subscriptions_of(provider)
            .get_subscription(&SubscriptionId::new("sub_any"))
            .await;
        assert!(result.is_ok(), "get_subscription failed: {result:?}");
    }

    #[test_trait]
    async fn cancels_a_subscription(provider: &impl PaymentProvider) {
        let result = subscriptions_of(provider)
            .cancel_subscription(&SubscriptionId::new("sub_any"))
            .await;
        assert!(result.is_ok(), "cancel_subscription failed: {result:?}");
    }

    #[test_trait]
    async fn reads_a_payment(provider: &impl PaymentProvider) {
        let result = provider.get_payment(&PaymentId::new("pi_any")).await;
        assert!(result.is_ok(), "get_payment failed: {result:?}");
    }

    #[test_trait]
    async fn refunds_a_payment(provider: &impl PaymentProvider) {
        let result = provider
            .refund(&PaymentId::new("pi_any"), None, Uuid::new_v4())
            .await;
        assert!(result.is_ok(), "refund failed: {result:?}");
    }

    #[test_trait]
    async fn lists_cards(provider: &impl PaymentProvider) {
        let result = provider.list_cards(&CustomerId::new("cus_any")).await;
        assert!(result.is_ok(), "list_cards failed: {result:?}");
    }

    #[test_trait]
    async fn lists_payments(provider: &impl PaymentProvider) {
        let result = provider
            .list_payments(&CustomerId::new("cus_any"), &Page::default())
            .await;
        assert!(result.is_ok(), "list_payments failed: {result:?}");
    }
}

fn subscriptions_of(provider: &impl PaymentProvider) -> &dyn Subscriptions {
    provider
        .subscriptions()
        .expect("this suite only runs against a provider with subscriptions")
}

fn subscription(minor_units: i64) -> SubscriptionRequest {
    let checkout = checkout(minor_units);
    SubscriptionRequest {
        reference: checkout.reference,
        amount: checkout.amount,
        description: checkout.description,
        buyer: checkout.buyer,
        return_url: checkout.return_url,
    }
}

fn checkout(minor_units: i64) -> CheckoutRequest {
    CheckoutRequest {
        reference: Uuid::new_v4(),
        amount: Money::from_minor(minor_units, iso::EUR),
        description: "Pro".to_owned(),
        buyer: Buyer {
            reference: Uuid::new_v4(),
            email: "buyer@example.test".to_owned(),
            customer: None,
        },
        return_url: "https://app.example.test/back"
            .parse()
            .expect("the URL should parse"),
    }
}
