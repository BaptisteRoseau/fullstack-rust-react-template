use uuid::Uuid;

use super::User;

/// The billing details of a user.
#[derive(Debug, Clone)]
pub struct UserInvoiceInfo {
    pub id: Uuid,
    pub user: User,
    pub address: String,
    pub zip_code: u32,
    pub city: String,
    pub country: String,
    pub company_name: Option<String>,
    pub company_code: Option<String>,
}
