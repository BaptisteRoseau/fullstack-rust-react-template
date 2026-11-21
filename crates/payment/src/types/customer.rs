use super::Metadata;
use crate::ids::CustomerId;

#[derive(Debug, Clone)]
pub struct Customer {
    pub id: CustomerId,
    pub email: String,
    pub name: Option<String>,
    pub metadata: Metadata,
}

#[derive(Debug, Clone)]
pub struct NewCustomer {
    pub email: String,
    pub name: Option<String>,
    pub metadata: Metadata,
}
