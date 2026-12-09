use sqlx::FromRow;
use time::PrimitiveDateTime;

#[derive(Debug, FromRow)]
pub struct StoreRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct WarehouseRow {
    pub id: String,
    pub store_id: Option<String>,
    pub code: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, sqlx::FromRow)]
pub struct WorkCenterRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: time::PrimitiveDateTime,
    pub updated_at: time::PrimitiveDateTime,
}

#[derive(Debug, sqlx::FromRow)]
pub struct StockAdjustmentRow {
    pub id: String,
    pub warehouse_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<String>,
    pub notes: Option<String>,
    pub created_at: time::PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockDisposalRow {
    pub id: String,
    pub warehouse_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub disposed_by: Option<String>,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct MonthlyApBalanceRow {
    pub id: String,
    pub warehouse_id: String,
    pub month: time::Date,
    pub total_amount: bigdecimal::BigDecimal,
    pub paid_amount: bigdecimal::BigDecimal,
    pub remaining_amount: bigdecimal::BigDecimal,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct ProductionBatchRow {
    pub id: String,
    pub product_id: String,
    pub batch_number: String,
    pub quantity_planned: i32,
    pub quantity_produced: i32,
    pub start_date: Option<PrimitiveDateTime>,
    pub end_date: Option<PrimitiveDateTime>,
    pub status: String,
    pub work_center_id: Option<String>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockOpnameRow {
    pub id: String,
    pub warehouse_id: String,
    pub product_id: String,
    pub physical_count: i32,
    pub system_count: i32,
    pub variance: i32,
    pub checked_by: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
}
