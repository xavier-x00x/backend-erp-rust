use crate::domain::{product_supplier::ProductSupplier, supplier::Supplier};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateSupplierRequest {
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
}

#[derive(serde::Serialize)]
pub struct SupplierResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
}

impl From<&Supplier> for SupplierResponse {
    fn from(supplier: &Supplier) -> Self {
        Self {
            id: supplier.id,
            code: supplier.code.clone(),
            name: supplier.name.clone(),
            contact_person: supplier.contact_person.clone(),
            email: supplier.email.clone(),
            phone: supplier.phone.clone(),
            address: supplier.address.clone(),
            is_active: supplier.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateProductSupplierRequest {
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: Option<i32>,
    pub min_order_quantity: Option<i32>,
    pub preferred_price: Option<bigdecimal::BigDecimal>,
}

#[derive(serde::Serialize)]
pub struct ProductSupplierResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub lead_time_days: i32,
    pub min_order_quantity: i32,
    pub preferred_price: Option<bigdecimal::BigDecimal>,
    pub is_active: bool,
}

impl From<&ProductSupplier> for ProductSupplierResponse {
    fn from(item: &ProductSupplier) -> Self {
        Self {
            id: item.id,
            product_id: item.product_id,
            supplier_id: item.supplier_id,
            lead_time_days: item.lead_time_days,
            min_order_quantity: item.min_order_quantity,
            preferred_price: item.preferred_price.clone(),
            is_active: item.is_active,
        }
    }
}
