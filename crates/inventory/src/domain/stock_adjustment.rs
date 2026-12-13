use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_REASON_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockAdjustment {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

impl StockAdjustment {
    pub fn new(
        warehouse_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        reason: impl Into<String>,
        reference_number: Option<String>,
        adjusted_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, StockAdjustmentError> {
        let reason = reason.into().trim().to_string();
        if reason.is_empty() || reason.chars().count() > MAX_REASON_LEN {
            return Err(StockAdjustmentError::InvalidReason);
        }
        if quantity == 0 {
            return Err(StockAdjustmentError::ZeroQuantity);
        }
        let reference_number = reference_number
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let notes = notes
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        Ok(Self {
            id: Uuid::now_v7(),
            warehouse_id,
            product_id,
            quantity,
            reason,
            reference_number,
            adjusted_by,
            notes,
            created_at: Timestamp::now(),
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StockAdjustmentError {
    #[error("alasan penyesuaian tidak valid")]
    InvalidReason,
    #[error("kuantitas tidak boleh nol")]
    ZeroQuantity,
}
