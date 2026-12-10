use crate::domain::customer::Customer;
use crate::domain::pos_register::PosRegister;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateCustomerRequest {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateCustomerRequest {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct CustomerResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
}

impl From<&Customer> for CustomerResponse {
    fn from(customer: &Customer) -> Self {
        Self {
            id: customer.id,
            code: customer.code.clone(),
            name: customer.name.clone(),
            email: customer.email.clone(),
            phone: customer.phone.clone(),
            address: customer.address.clone(),
            tax_id: customer.tax_id.clone(),
            is_active: customer.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePosRegisterRequest {
    pub name: String,
    pub code: String,
    /// Dikirim sebagai string, mis. "150000.50"; kosong berarti 0.
    pub starting_cash: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdatePosRegisterRequest {
    pub name: String,
    pub code: String,
    pub starting_cash: String,
    pub status: String,
}

#[derive(serde::Serialize)]
pub struct PosRegisterResponse {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub status: String,
    pub starting_cash: String,
}

impl From<&PosRegister> for PosRegisterResponse {
    fn from(register: &PosRegister) -> Self {
        Self {
            id: register.id,
            name: register.name.clone(),
            code: register.code.clone(),
            status: register.status.as_str().to_string(),
            starting_cash: register.starting_cash.to_string(),
        }
    }
}
