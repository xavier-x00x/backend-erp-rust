use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize)]
pub struct StockValuationItem {
    pub product_id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub category_name: String,
    pub uom_name: String,
    pub quantity: BigDecimal,
    pub reserved_qty: BigDecimal,
    pub available_qty: BigDecimal,
    pub average_buy_price: BigDecimal,
    pub total_asset_value: BigDecimal,
    pub stock_status: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct StockValuationReport {
    pub warehouse_id: Option<Uuid>,
    pub warehouse_name: String,
    pub as_of_date: Timestamp,
    pub total_sku_count: i64,
    pub total_quantity: BigDecimal,
    pub total_valuation: BigDecimal,
    pub items: Vec<StockValuationItem>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct StockMovementLine {
    pub movement_date: Timestamp,
    pub movement_type: String,
    pub document_number: String,
    pub notes: String,
    pub in_qty: BigDecimal,
    pub out_qty: BigDecimal,
    pub unit_cost: BigDecimal,
    pub running_qty: BigDecimal,
    pub running_value: BigDecimal,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct StockMovementReport {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub product_id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub beginning_qty: BigDecimal,
    pub beginning_value: BigDecimal,
    pub total_incoming_qty: BigDecimal,
    pub total_outgoing_qty: BigDecimal,
    pub ending_qty: BigDecimal,
    pub ending_average_cost: BigDecimal,
    pub ending_value: BigDecimal,
    pub movements: Vec<StockMovementLine>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LowStockAlertItem {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub product_id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub category_name: String,
    pub current_quantity: BigDecimal,
    pub minimum_stock: BigDecimal,
    pub reorder_qty_needed: BigDecimal,
    pub average_buy_price: BigDecimal,
    pub estimated_reorder_cost: BigDecimal,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DCStockShortageItem {
    pub store_id: Uuid,
    pub store_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub uom_code: String,
    pub calculated_date: Timestamp,
    pub qty_requested: BigDecimal,
    pub dc_available_stock: BigDecimal,
    pub qty_supplied: BigDecimal,
    pub shortage_qty: BigDecimal,
    pub service_level_pct: BigDecimal,
    pub shortage_reason: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct UnreceivedTransferItem {
    pub transfer_id: Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: Uuid,
    pub from_warehouse_name: String,
    pub to_warehouse_id: Uuid,
    pub to_warehouse_name: String,
    pub transfer_date: Timestamp,
    pub shipped_at: Option<Timestamp>,
    pub days_in_transit: i64,
    pub driver_name: String,
    pub vehicle_number: String,
    pub total_items: i64,
    pub total_qty_sent: BigDecimal,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct UnfulfilledTransferReport {
    pub source_warehouse_id: Option<Uuid>,
    pub destination_warehouse_id: Option<Uuid>,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub total_shortage_events: i64,
    pub total_requested_qty: BigDecimal,
    pub total_supplied_qty: BigDecimal,
    pub total_shortage_qty: BigDecimal,
    pub overall_service_level_pct: BigDecimal,
    pub dc_shortage_items: Vec<DCStockShortageItem>,
    pub total_in_transit_orders: i64,
    pub total_in_transit_qty: BigDecimal,
    pub unreceived_transfers: Vec<UnreceivedTransferItem>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DeadStockItem {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub product_id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub category_name: String,
    pub uom_name: String,
    pub current_quantity: BigDecimal,
    pub average_buy_price: BigDecimal,
    pub tied_up_capital: BigDecimal,
    pub total_qty_sold_in_period: BigDecimal,
    pub last_sold_date: Option<Timestamp>,
    pub days_inactive: i64,
    pub classification: String,
    pub action_recommendation: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DeadStockReport {
    pub warehouse_id: Option<Uuid>,
    pub warehouse_name: String,
    pub inactive_days_threshold: i64,
    pub as_of_date: Timestamp,
    pub total_dead_stock_skus: i64,
    pub total_dead_stock_units: BigDecimal,
    pub total_tied_up_capital: BigDecimal,
    pub items: Vec<DeadStockItem>,
}
