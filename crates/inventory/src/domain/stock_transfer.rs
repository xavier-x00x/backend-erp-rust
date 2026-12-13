use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct StockTransferItem {
    pub id: Uuid,
    pub transfer_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub uom_id: Uuid,
    pub uom_code: String,
    pub qty_requested: BigDecimal,
    pub qty_sent: BigDecimal,
    pub qty_received: BigDecimal,
    pub qty_damaged: BigDecimal,
    pub qty_lost: BigDecimal,
    pub qty_over: BigDecimal,
    pub expiry_date: Option<Timestamp>,
    pub batch_number: Option<String>,
    pub return_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone)]
pub struct StockTransfer {
    pub id: Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub transfer_date: Timestamp,
    pub transfer_type: String,
    pub status: String,
    pub driver_name: Option<String>,
    pub vehicle_number: Option<String>,
    pub notes: Option<String>,
    pub parent_transfer_id: Option<Uuid>,
    pub shipped_at: Option<Timestamp>,
    pub shipped_by_id: Option<Uuid>,
    pub received_at: Option<Timestamp>,
    pub received_by_id: Option<Uuid>,
    pub items: Vec<StockTransferItem>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub const STATUS_DRAFT: &str = "DRAFT";
pub const STATUS_SHIPPED: &str = "SHIPPED";
pub const STATUS_RECEIVED: &str = "RECEIVED";
pub const STATUS_CANCELLED: &str = "CANCELLED";

pub const TYPE_STANDARD: &str = "STANDARD";
pub const TYPE_RETURN_DIRECT_REJECT: &str = "RETURN_DIRECT_REJECT";
pub const TYPE_RETURN_DAMAGED: &str = "RETURN_DAMAGED";
pub const TYPE_RETURN_EXPIRY: &str = "RETURN_EXPIRY";
pub const TYPE_RETURN_SLOW_MOVING: &str = "RETURN_SLOW_MOVING";
pub const TYPE_RETURN_OVER: &str = "RETURN_OVER";

impl StockTransfer {
    #[allow(clippy::too_many_arguments)]
    pub fn new_draft(
        id: Uuid,
        transfer_number: String,
        from_warehouse_id: Uuid,
        to_warehouse_id: Uuid,
        transfer_date: Timestamp,
        driver_name: Option<String>,
        vehicle_number: Option<String>,
        notes: Option<String>,
        items: Vec<StockTransferItem>,
        now: Timestamp,
    ) -> Self {
        Self {
            id,
            transfer_number,
            from_warehouse_id,
            to_warehouse_id,
            transfer_date,
            transfer_type: TYPE_STANDARD.to_string(),
            status: STATUS_DRAFT.to_string(),
            driver_name,
            vehicle_number,
            notes,
            parent_transfer_id: None,
            shipped_at: None,
            shipped_by_id: None,
            received_at: None,
            received_by_id: None,
            items,
            created_at: now,
            updated_at: now,
        }
    }
}
