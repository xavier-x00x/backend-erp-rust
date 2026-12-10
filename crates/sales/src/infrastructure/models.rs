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

#[derive(Debug, FromRow)]
pub struct PosSessionRow {
    pub id: String,
    pub pos_register_id: String,
    pub user_id: String,
    pub start_time: PrimitiveDateTime,
    pub end_time: Option<PrimitiveDateTime>,
    pub start_cash: bigdecimal::BigDecimal,
    pub expected_cash: bigdecimal::BigDecimal,
    pub end_cash: Option<bigdecimal::BigDecimal>,
    pub cash_difference: Option<bigdecimal::BigDecimal>,
    pub status: String,
    pub z_report_generated: bool,
    pub created_at: PrimitiveDateTime,
}
