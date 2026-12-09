use sqlx::FromRow;
use time::PrimitiveDateTime;

#[derive(Debug, FromRow)]
pub struct SupplierRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub contact_person: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
