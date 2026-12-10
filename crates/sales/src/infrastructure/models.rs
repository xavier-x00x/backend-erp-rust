use sqlx::FromRow;
use time::PrimitiveDateTime;

#[derive(Debug, FromRow)]
pub struct CustomerRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PosRegisterRow {
    pub id: String,
    pub name: String,
    pub code: String,
    pub status: String,
    pub starting_cash: bigdecimal::BigDecimal,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
