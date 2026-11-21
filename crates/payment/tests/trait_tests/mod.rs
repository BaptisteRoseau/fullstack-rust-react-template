//! The `PaymentGateway` trait suite, split in two. [`contract`] holds what every backend
//! must do, including one that only returns canned data. [`stateful`] holds what needs the
//! backend to remember earlier calls.

pub mod agent;
pub mod contract;
pub mod stateful;

use payment::ids::{CustomerId, IdempotencyKey, PlanId};
use payment::money::{Money, iso};
use payment::traits::Customers;
use payment::types::{
    Customer, Metadata, NewCustomer, NewInvoice, NewInvoiceLine, PaymentRequest,
    SubscriptionRequest,
};
use uuid::Uuid;

pub fn key() -> IdempotencyKey {
    IdempotencyKey::generate()
}

pub fn usd(minor_units: i64) -> Money {
    Money::from_minor(minor_units, iso::USD)
}

pub async fn new_customer(gateway: &impl Customers) -> Customer {
    let customer = NewCustomer {
        email: format!("{}@example.test", Uuid::new_v4()),
        name: Some("Test Customer".to_owned()),
        metadata: Metadata::default(),
    };
    gateway
        .create_customer(&customer, &key())
        .await
        .expect("create_customer failed")
}

pub fn payment_request(customer: &CustomerId, amount: Money) -> PaymentRequest {
    PaymentRequest {
        customer: customer.clone(),
        amount,
        payment_method: None,
        description: None,
        return_url: None,
        metadata: Metadata::default(),
    }
}

pub fn subscription_request(customer: &CustomerId, quantity: u32) -> SubscriptionRequest {
    SubscriptionRequest {
        customer: customer.clone(),
        plan: PlanId::new("price_basic"),
        quantity,
        payment_method: None,
        trial_days: None,
        metadata: Metadata::default(),
    }
}

pub fn invoice_line(minor_units: i64, quantity: u32) -> NewInvoiceLine {
    NewInvoiceLine {
        description: "Consulting".to_owned(),
        amount: usd(minor_units),
        quantity,
    }
}

pub fn invoice_request(customer: &CustomerId, lines: Vec<NewInvoiceLine>) -> NewInvoice {
    NewInvoice {
        customer: customer.clone(),
        lines,
        due_in_days: Some(14),
        metadata: Metadata::default(),
    }
}
