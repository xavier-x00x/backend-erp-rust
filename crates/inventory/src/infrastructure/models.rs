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
    pub quantity: bigdecimal::BigDecimal,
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
    pub quantity: bigdecimal::BigDecimal,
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
    pub warehouse_id: Option<String>,
    pub batch_number: String,
    pub quantity_planned: bigdecimal::BigDecimal,
    pub quantity_produced: bigdecimal::BigDecimal,
    pub start_date: Option<PrimitiveDateTime>,
    pub end_date: Option<PrimitiveDateTime>,
    pub status: String,
    pub work_center_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockOpnameRow {
    pub id: String,
    pub warehouse_id: String,
    pub product_id: String,
    pub physical_count: bigdecimal::BigDecimal,
    pub system_count: bigdecimal::BigDecimal,
    pub variance: bigdecimal::BigDecimal,
    pub checked_by: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockTransferRow {
    pub id: String,
    pub transfer_number: String,
    pub from_warehouse_id: String,
    pub to_warehouse_id: String,
    pub transfer_date: PrimitiveDateTime,
    pub transfer_type: String,
    pub status: String,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub parent_transfer_id: Option<String>,
    pub shipped_at: Option<PrimitiveDateTime>,
    pub shipped_by_id: Option<String>,
    pub received_at: Option<PrimitiveDateTime>,
    pub received_by_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockTransferItemRow {
    pub id: String,
    pub transfer_id: String,
    pub product_id: String,
    pub product_name: String,
    pub uom_id: String,
    pub uom_code: String,
    pub qty_requested: bigdecimal::BigDecimal,
    pub qty_sent: bigdecimal::BigDecimal,
    pub qty_received: bigdecimal::BigDecimal,
    pub qty_damaged: bigdecimal::BigDecimal,
    pub qty_lost: bigdecimal::BigDecimal,
    pub qty_over: bigdecimal::BigDecimal,
    pub expiry_date: Option<PrimitiveDateTime>,
    pub batch_number: Option<String>,
    pub return_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct InventoryStockRow {
    pub id: String,
    pub warehouse_id: String,
    pub product_id: String,
    pub quantity: bigdecimal::BigDecimal,
    pub reserved_qty: bigdecimal::BigDecimal,
    pub average_buy_price: bigdecimal::BigDecimal,
    pub last_audit_at: Option<PrimitiveDateTime>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct ProductionPlanRow {
    pub id: String,
    pub warehouse_id: String,
    pub work_center_id: String,
    pub product_id: String,
    pub product_name: String,
    pub uom_id: String,
    pub uom_code: String,
    pub current_stock: bigdecimal::BigDecimal,
    pub safety_stock: bigdecimal::BigDecimal,
    pub dynamic_safety_stock: bigdecimal::BigDecimal,
    pub max_stock_qty: bigdecimal::BigDecimal,
    pub reorder_point: bigdecimal::BigDecimal,
    pub average_daily_sales: bigdecimal::BigDecimal,
    pub lead_time_days: i32,
    pub lead_time_demand: bigdecimal::BigDecimal,
    pub recommended_produce_qty: bigdecimal::BigDecimal,
    pub produce_qty: bigdecimal::BigDecimal,
    pub is_selected: bool,
    pub calculated_date: PrimitiveDateTime,
    pub status: String,
    pub processed_by: Option<String>,
    pub processed_at: Option<PrimitiveDateTime>,
    pub production_batch_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct StockTransferPlanningRow {
    pub id: String,
    pub store_id: String,
    pub destination_warehouse_id: String,
    pub source_warehouse_id: String,
    pub product_id: String,
    pub product_name: String,
    pub uom_id: String,
    pub uom_code: String,
    pub current_stock: bigdecimal::BigDecimal,
    pub safety_stock: bigdecimal::BigDecimal,
    pub dynamic_safety_stock: bigdecimal::BigDecimal,
    pub max_stock_qty: bigdecimal::BigDecimal,
    pub reorder_point: bigdecimal::BigDecimal,
    pub average_daily_sales: bigdecimal::BigDecimal,
    pub lead_time_days: i32,
    pub lead_time_demand: bigdecimal::BigDecimal,
    pub dc_available_stock: bigdecimal::BigDecimal,
    pub dc_deficit_qty: bigdecimal::BigDecimal,
    pub has_bom: bool,
    pub recommended_transfer_qty: bigdecimal::BigDecimal,
    pub transfer_qty: bigdecimal::BigDecimal,
    pub is_selected: bool,
    pub calculated_date: PrimitiveDateTime,
    pub status: String,
    pub processed_by: Option<String>,
    pub processed_at: Option<PrimitiveDateTime>,
    pub stock_transfer_id: Option<String>,
    pub production_plan_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
