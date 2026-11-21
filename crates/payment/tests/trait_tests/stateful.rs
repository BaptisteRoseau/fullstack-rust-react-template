use payment::PaymentError;
use payment::PaymentGateway;
use payment::ids::{IdempotencyKey, PlanId};
use payment::money::{Money, iso};
use payment::types::{
    CancelAt, CardUpdate, InvoiceStatus, Metadata, NewCustomer, Page, PaymentStatus,
    SubscriptionStatus,
};
use test_trait::{test_trait, test_trait_suite};

use super::agent::ProviderAgent;
use super::{
    invoice_line, invoice_request, key, new_customer, payment_request,
    subscription_request, usd,
};

/// Behaviour that needs the backend to remember earlier calls. A stateless backend cannot run it.
///
/// When adding a test here:
/// - take the subject as `&impl PaymentGateway` and the agent as `&impl ProviderAgent`
/// - give every test its own customer, trials share one subject and run in parallel
#[test_trait_suite]
pub mod suite {
    use super::*;

    #[test_trait]
    async fn reads_back_the_customer_it_created(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let created = new_customer(gateway).await;
        let read = gateway
            .get_customer(&created.id)
            .await
            .expect("get_customer failed");
        assert_eq!(
            read.email, created.email,
            "email changed: read={read:?} created={created:?}"
        );
    }

    #[test_trait]
    async fn reports_an_unknown_customer_as_not_found(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let result = gateway
            .get_customer(&payment::ids::CustomerId::new("cus_nope"))
            .await;
        assert!(
            matches!(result, Err(PaymentError::NotFound(_))),
            "expected NotFound, got {result:?}"
        );
    }

    #[test_trait]
    async fn forgets_a_deleted_customer(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        gateway
            .delete_customer(&customer.id, &key())
            .await
            .expect("delete_customer failed");
        let result = gateway.get_customer(&customer.id).await;
        assert!(
            matches!(result, Err(PaymentError::NotFound(_))),
            "expected NotFound after delete, got {result:?}"
        );
    }

    #[test_trait]
    async fn replays_the_same_customer_for_the_same_key(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let input = NewCustomer {
            email: format!("{}@example.test", uuid::Uuid::new_v4()),
            name: None,
            metadata: Metadata::default(),
        };
        let same_key = IdempotencyKey::generate();
        let first = gateway
            .create_customer(&input, &same_key)
            .await
            .expect("first create failed");
        let second = gateway
            .create_customer(&input, &same_key)
            .await
            .expect("second create failed");
        assert_eq!(first.id, second.id, "a retry created a second customer");
    }

    #[test_trait]
    async fn refuses_a_key_reused_with_other_parameters(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let same_key = IdempotencyKey::generate();
        let mut input = NewCustomer {
            email: format!("{}@example.test", uuid::Uuid::new_v4()),
            name: None,
            metadata: Metadata::default(),
        };
        gateway
            .create_customer(&input, &same_key)
            .await
            .expect("first create failed");
        input.email = format!("{}@example.test", uuid::Uuid::new_v4());
        let result = gateway.create_customer(&input, &same_key).await;
        assert!(
            matches!(result, Err(PaymentError::IdempotencyConflict)),
            "expected IdempotencyConflict, got {result:?}"
        );
    }

    #[test_trait]
    async fn charges_a_saved_card_at_once(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let card = agent.attach_card(&customer.id).await;
        let mut request = payment_request(&customer.id, usd(2500));
        request.payment_method = Some(card);
        let payment = gateway
            .create_payment(&request, &key())
            .await
            .expect("create_payment failed");
        assert_eq!(
            payment.status,
            PaymentStatus::Succeeded,
            "unexpected status: {payment:?}"
        );
        assert_eq!(payment.amount, usd(2500), "amount changed: {payment:?}");
    }

    #[test_trait]
    async fn waits_for_a_card_when_none_is_given(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let payment = gateway
            .create_payment(&payment_request(&customer.id, usd(2500)), &key())
            .await
            .expect("create_payment failed");
        assert_eq!(
            payment.status,
            PaymentStatus::RequiresPaymentMethod,
            "unexpected status: {payment:?}"
        );
        assert!(
            payment.client_secret.is_some(),
            "expected a client secret: {payment:?}"
        );
    }

    #[test_trait]
    async fn cancels_an_unpaid_payment_only(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let unpaid = gateway
            .create_payment(&payment_request(&customer.id, usd(100)), &key())
            .await
            .expect("create_payment failed");
        let canceled = gateway
            .cancel_payment(&unpaid.id, &key())
            .await
            .expect("cancel failed");
        assert_eq!(
            canceled.status,
            PaymentStatus::Canceled,
            "unexpected status: {canceled:?}"
        );

        let card = agent.attach_card(&customer.id).await;
        let mut request = payment_request(&customer.id, usd(100));
        request.payment_method = Some(card);
        let paid = gateway
            .create_payment(&request, &key())
            .await
            .expect("create_payment failed");
        let result = gateway.cancel_payment(&paid.id, &key()).await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState canceling a paid payment, got {result:?}"
        );
    }

    #[test_trait]
    async fn refunds_part_then_the_rest_but_never_more(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let card = agent.attach_card(&customer.id).await;
        let mut request = payment_request(&customer.id, usd(1000));
        request.payment_method = Some(card);
        let payment = gateway
            .create_payment(&request, &key())
            .await
            .expect("create_payment failed");

        let part = gateway
            .refund_payment(&payment.id, Some(&usd(400)), &key())
            .await
            .expect("partial refund failed");
        assert_eq!(part.amount, usd(400), "partial refund amount: {part:?}");

        let rest = gateway
            .refund_payment(&payment.id, None, &key())
            .await
            .expect("full refund failed");
        assert_eq!(rest.amount, usd(600), "remaining refund amount: {rest:?}");

        let result = gateway
            .refund_payment(&payment.id, Some(&usd(1)), &key())
            .await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState over-refunding, got {result:?}"
        );
    }

    #[test_trait]
    async fn refuses_to_refund_an_unpaid_payment(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let payment = gateway
            .create_payment(&payment_request(&customer.id, usd(100)), &key())
            .await
            .expect("create_payment failed");
        let result = gateway.refund_payment(&payment.id, None, &key()).await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState refunding an unpaid payment, got {result:?}"
        );
    }

    #[test_trait]
    async fn charges_zero_decimal_currencies_in_whole_units(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let card = agent.attach_card(&customer.id).await;
        let mut request = payment_request(&customer.id, Money::from_minor(500, iso::JPY));
        request.payment_method = Some(card);
        let payment = gateway
            .create_payment(&request, &key())
            .await
            .expect("create_payment failed");
        assert_eq!(
            payment.amount.try_to_minor_units(),
            Ok(500),
            "yen amount changed: {payment:?}"
        );
    }

    #[test_trait]
    async fn lists_updates_defaults_and_removes_cards(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let first = agent.attach_card(&customer.id).await;
        let second = agent.attach_card(&customer.id).await;

        let cards = gateway
            .list_cards(&customer.id)
            .await
            .expect("list_cards failed");
        assert_eq!(cards.len(), 2, "expected two cards, got {cards:?}");

        gateway
            .set_default_card(&customer.id, &second, &key())
            .await
            .expect("set_default_card failed");
        let cards = gateway
            .list_cards(&customer.id)
            .await
            .expect("list_cards failed");
        let defaults: Vec<_> = cards
            .iter()
            .filter(|card| card.is_default)
            .map(|card| &card.id)
            .collect();
        assert_eq!(
            defaults,
            vec![&second],
            "default card after the switch: {cards:?}"
        );

        let update = CardUpdate {
            expiry_month: Some(12),
            expiry_year: Some(2031),
            billing_name: None,
        };
        let updated = gateway
            .update_card(&customer.id, &first, &update, &key())
            .await
            .expect("update_card failed");
        assert_eq!(
            (updated.expiry_month, updated.expiry_year),
            (12, 2031),
            "expiry after update: {updated:?}"
        );

        gateway
            .remove_card(&customer.id, &first, &key())
            .await
            .expect("remove_card failed");
        let cards = gateway
            .list_cards(&customer.id)
            .await
            .expect("list_cards failed");
        assert_eq!(
            cards.len(),
            1,
            "expected one card after removal, got {cards:?}"
        );
    }

    #[test_trait]
    async fn follows_a_subscription_through_its_life(
        gateway: &impl PaymentGateway,
        agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let card = agent.attach_card(&customer.id).await;
        let mut request = subscription_request(&customer.id, 1);
        request.payment_method = Some(card);
        let created = gateway
            .create_subscription(&request, &key())
            .await
            .expect("create failed");
        assert_eq!(
            created.status,
            SubscriptionStatus::Active,
            "status on creation: {created:?}"
        );

        let plan = PlanId::new("price_pro");
        let changed = gateway
            .change_plan(&created.id, &plan, &key())
            .await
            .expect("change_plan failed");
        assert_eq!(changed.plan, plan, "plan after the change: {changed:?}");

        let ending = gateway
            .cancel_subscription(&created.id, CancelAt::PeriodEnd, &key())
            .await
            .expect("cancel at period end failed");
        assert!(
            ending.cancel_at_period_end,
            "expected a pending cancellation: {ending:?}"
        );

        let resumed = gateway
            .resume_subscription(&created.id, &key())
            .await
            .expect("resume failed");
        assert!(
            !resumed.cancel_at_period_end,
            "expected the cancellation lifted: {resumed:?}"
        );

        let canceled = gateway
            .cancel_subscription(&created.id, CancelAt::Immediately, &key())
            .await
            .expect("immediate cancel failed");
        assert_eq!(
            canceled.status,
            SubscriptionStatus::Canceled,
            "status after cancel: {canceled:?}"
        );

        let result = gateway.change_plan(&created.id, &plan, &key()).await;
        assert!(
            matches!(result, Err(PaymentError::InvalidState(_))),
            "expected InvalidState changing a canceled subscription, got {result:?}"
        );

        let listed = gateway
            .list_subscriptions(&customer.id)
            .await
            .expect("list failed");
        assert_eq!(listed.len(), 1, "expected one subscription, got {listed:?}");
    }

    #[test_trait]
    async fn leaves_a_subscription_incomplete_without_a_card(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let subscription = gateway
            .create_subscription(&subscription_request(&customer.id, 1), &key())
            .await
            .expect("create failed");
        assert_eq!(
            subscription.status,
            SubscriptionStatus::Incomplete,
            "status without a card: {subscription:?}"
        );
    }

    #[test_trait]
    async fn totals_an_invoice_and_walks_it_to_a_pdf(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let lines = vec![invoice_line(1500, 2), invoice_line(250, 1)];
        let draft = gateway
            .create_invoice(&invoice_request(&customer.id, lines), &key())
            .await
            .expect("create_invoice failed");
        assert_eq!(draft.total, usd(3250), "invoice total: {draft:?}");
        assert_eq!(
            draft.status,
            InvoiceStatus::Draft,
            "status on creation: {draft:?}"
        );

        let early = gateway.download_invoice_pdf(&draft.id).await;
        assert!(
            matches!(early, Err(PaymentError::InvalidState(_))),
            "expected InvalidState for a draft PDF, got {early:?}"
        );

        let open = gateway
            .finalize_invoice(&draft.id, &key())
            .await
            .expect("finalize failed");
        assert_eq!(
            open.status,
            InvoiceStatus::Open,
            "status after finalize: {open:?}"
        );
        assert!(open.pdf_url.is_some(), "expected a PDF url: {open:?}");

        let pdf = gateway
            .download_invoice_pdf(&draft.id)
            .await
            .expect("download failed");
        assert!(
            pdf.starts_with(b"%PDF"),
            "not a PDF, starts with {:?}",
            &pdf[..pdf.len().min(8)]
        );
    }

    #[test_trait]
    async fn voids_an_invoice_once(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let draft = gateway
            .create_invoice(
                &invoice_request(&customer.id, vec![invoice_line(100, 1)]),
                &key(),
            )
            .await
            .expect("create_invoice failed");
        let voided = gateway
            .void_invoice(&draft.id, &key())
            .await
            .expect("void failed");
        assert_eq!(
            voided.status,
            InvoiceStatus::Void,
            "status after void: {voided:?}"
        );
        let again = gateway.void_invoice(&draft.id, &key()).await;
        assert!(
            matches!(again, Err(PaymentError::InvalidState(_))),
            "expected InvalidState voiding twice, got {again:?}"
        );
    }

    #[test_trait]
    async fn pages_invoices_newest_first(
        gateway: &impl PaymentGateway,
        _agent: &impl ProviderAgent,
    ) {
        let customer = new_customer(gateway).await;
        let mut ids = Vec::new();
        for _ in 0..3 {
            let invoice = gateway
                .create_invoice(
                    &invoice_request(&customer.id, vec![invoice_line(100, 1)]),
                    &key(),
                )
                .await
                .expect("create_invoice failed");
            ids.push(invoice.id);
        }
        let first_page = Page {
            limit: 2,
            starting_after: None,
        };
        let first = gateway
            .list_invoices(&customer.id, &first_page)
            .await
            .expect("page 1 failed");
        assert_eq!(
            first.iter().map(|invoice| &invoice.id).collect::<Vec<_>>(),
            vec![&ids[2], &ids[1]],
            "first page: {first:?}"
        );
        let second_page = Page {
            limit: 2,
            starting_after: Some(ids[1].to_string()),
        };
        let second = gateway
            .list_invoices(&customer.id, &second_page)
            .await
            .expect("page 2 failed");
        assert_eq!(
            second.iter().map(|invoice| &invoice.id).collect::<Vec<_>>(),
            vec![&ids[0]],
            "second page: {second:?}"
        );
    }
}
