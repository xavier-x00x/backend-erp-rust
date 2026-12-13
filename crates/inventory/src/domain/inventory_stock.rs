use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct InventoryStock {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub reserved_qty: BigDecimal,
    pub average_buy_price: BigDecimal,
    pub last_audit_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
