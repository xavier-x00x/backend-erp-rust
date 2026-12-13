use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_REASON_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockDisposal {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub reason: String,
    pub reference_number: Option<String>,
    pub disposed_by: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

impl StockDisposal {
    pub fn new(
        warehouse_id: Uuid,
        product_id: Uuid,
        quantity: BigDecimal,
        reason: impl Into<String>,
        reference_number: Option<String>,
        disposed_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, StockDisposalError> {
        let reason = reason.into().trim().to_string();
        if reason.is_empty() || reason.chars().count() > MAX_REASON_LEN {
            return Err(StockDisposalError::InvalidReason);
        }
        if quantity <= 0 {
            return Err(StockDisposalError::InvalidQuantity);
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
            disposed_by,
            notes,
            created_at: Timestamp::now(),
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StockDisposalError {
    #[error("alasan pembuangan tidak valid")]
    InvalidReason,
    #[error("kuantitas harus lebih dari nol")]
    InvalidQuantity,
}
