use payment::PaymentError;
use payment::PaymentGateway;
use payment::ids::{CustomerId, PaymentId, PaymentMethodId};
use payment::money::{Money, iso};
use payment::types::{CardUpdate, Page, PaymentEvent};
use test_trait::{test_trait, test_trait_suite};

use super::agent::ProviderAgent;
use super::{
    invoice_line, invoice_request, key, new_customer, payment_request,
    subscription_request, usd,
};

/// Behaviour every backend must have, including one that only returns canned data.
///
/// When adding a test here:
/// - assert shapes and rejected input, never values a stateless backend could not echo
/// - take the subject as `&impl PaymentGateway`, plus `&impl ProviderAgent` for webhooks
#[test_trait_suite]
pub mod suite {
    use super::*;

    #[test_trait]
    async fn creates_a_customer(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        assert!(
            !customer.id.as_str().is_empty(),
            "expected a customer id, got {:?}",
            customer.id
        );
    }

    #[test_trait]
    async fn reads_back_a_created_customer(gateway: &impl PaymentGateway) {
        let created = new_customer(gateway).await;
        let read = gateway.get_customer(&created.id).await;
        assert!(
            read.is_ok(),
            "get_customer failed for {}: {read:?}",
            created.id
        );
    }

    #[test_trait]
    async fn creates_a_payment(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let payment = gateway
            .create_payment(&payment_request(&customer.id, usd(1999)), &key())
            .await
            .expect("create_payment failed");
        assert!(
            !payment.id.as_str().is_empty(),
            "expected a payment id, got {:?}",
            payment.id
        );
    }

    #[test_trait]
    async fn rejects_a_zero_payment(gateway: &impl PaymentGateway) {
        let result = gateway
            .create_payment(
                &payment_request(&CustomerId::new("cus_any"), usd(0)),
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount for a zero payment, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_a_negative_payment(gateway: &impl PaymentGateway) {
        let result = gateway
            .create_payment(
                &payment_request(&CustomerId::new("cus_any"), usd(-500)),
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount for a negative payment, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_an_amount_finer_than_the_currency(gateway: &impl PaymentGateway) {
        let amount = Money::from_str("1.005", iso::USD).expect("amount should parse");
        let result = gateway
            .create_payment(
                &payment_request(&CustomerId::new("cus_any"), amount),
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::Money(_))),
            "expected a Money error for a fractional cent, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_a_zero_refund(gateway: &impl PaymentGateway) {
        let result = gateway
            .refund_payment(&PaymentId::new("pi_any"), Some(&usd(0)), &key())
            .await;
        assert!(
            matches!(result, Err(PaymentError::NonPositiveAmount)),
            "expected NonPositiveAmount for a zero refund, got {result:?}"
        );
    }

    #[test_trait]
    async fn starts_a_card_setup(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let session = gateway
            .begin_card_setup(&customer.id, &key())
            .await
            .expect("begin_card_setup failed");
        assert!(
            !session.client_secret.expose().is_empty(),
            "expected a client secret for the card setup"
        );
    }

    #[test_trait]
    async fn lists_cards(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let cards = gateway.list_cards(&customer.id).await;
        assert!(cards.is_ok(), "list_cards failed: {cards:?}");
    }

    #[test_trait]
    async fn rejects_an_expiry_month_outside_the_calendar(gateway: &impl PaymentGateway) {
        let update = CardUpdate {
            expiry_month: Some(13),
            ..CardUpdate::default()
        };
        let result = gateway
            .update_card(
                &CustomerId::new("cus_any"),
                &PaymentMethodId::new("pm_any"),
                &update,
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState for month 13, got {result:?}"
        );
    }

    #[test_trait]
    async fn creates_a_subscription(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let subscription = gateway
            .create_subscription(&subscription_request(&customer.id, 1), &key())
            .await
            .expect("create_subscription failed");
        assert!(
            !subscription.id.as_str().is_empty(),
            "expected a subscription id, got {:?}",
            subscription.id
        );
    }

    #[test_trait]
    async fn rejects_a_subscription_of_zero_seats(gateway: &impl PaymentGateway) {
        let result = gateway
            .create_subscription(
                &subscription_request(&CustomerId::new("cus_any"), 0),
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState for quantity 0, got {result:?}"
        );
    }

    #[test_trait]
    async fn creates_an_invoice(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let invoice = gateway
            .create_invoice(
                &invoice_request(&customer.id, vec![invoice_line(1500, 2)]),
                &key(),
            )
            .await
            .expect("create_invoice failed");
        assert!(
            !invoice.id.as_str().is_empty(),
            "expected an invoice id, got {:?}",
            invoice.id
        );
    }

    #[test_trait]
    async fn rejects_an_invoice_without_lines(gateway: &impl PaymentGateway) {
        let result = gateway
            .create_invoice(
                &invoice_request(&CustomerId::new("cus_any"), vec![]),
                &key(),
            )
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState for an empty invoice, got {result:?}"
        );
    }

    #[test_trait]
    async fn lists_invoices(gateway: &impl PaymentGateway) {
        let customer = new_customer(gateway).await;
        let invoices = gateway.list_invoices(&customer.id, &Page::default()).await;
        assert!(invoices.is_ok(), "list_invoices failed: {invoices:?}");
    }

    #[test_trait]
    async fn accepts_a_signed_event_it_does_not_handle(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let payload = agent.unknown_event_payload("evt_contract_1");
        let header = agent.sign_webhook(&payload, 0);
        let event = gateway
            .parse_event(&payload, &header)
            .expect("parse_event failed");
        assert!(
            matches!(&event, PaymentEvent::Ignored { id, .. } if id.as_str() == "evt_contract_1"),
            "expected Ignored for evt_contract_1, got {event:?}"
        );
    }

    #[test_trait]
    async fn rejects_a_tampered_payload(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let payload = agent.unknown_event_payload("evt_contract_2");
        let header = agent.sign_webhook(&payload, 0);
        let tampered = agent.unknown_event_payload("evt_contract_other");
        let result = gateway.parse_event(&tampered, &header);
        assert!(
            matches!(result, Err(PaymentError::InvalidSignature)),
            "expected InvalidSignature for a tampered body, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_an_old_signature(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let payload = agent.unknown_event_payload("evt_contract_3");
        let header = agent.sign_webhook(&payload, 3600);
        let result = gateway.parse_event(&payload, &header);
        assert!(
            matches!(result, Err(PaymentError::StaleWebhook)),
            "expected StaleWebhook for an hour old signature, got {result:?}"
        );
    }

    #[test_trait]
    async fn rejects_a_missing_signature(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let payload = agent.unknown_event_payload("evt_contract_4");
        let result = gateway.parse_event(&payload, "");
        assert!(
            matches!(result, Err(PaymentError::InvalidSignature)),
            "expected InvalidSignature for an empty header, got {result:?}"
        );
    }
}
