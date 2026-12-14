use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockOpname {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub physical_count: BigDecimal,
    pub system_count: BigDecimal,
    pub variance: BigDecimal,
    pub checked_by: Option<Uuid>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
}

impl StockOpname {
    pub fn new(
        warehouse_id: Uuid,
        product_id: Uuid,
        physical_count: BigDecimal,
        system_count: BigDecimal,
        checked_by: Option<Uuid>,
        notes: Option<String>,
    ) -> Result<Self, StockOpnameError> {
        if physical_count < 0 || system_count < 0 {
            return Err(StockOpnameError::InvalidCount);
        }
        let notes = notes
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        Ok(Self {
            id: Uuid::now_v7(),
            warehouse_id,
            product_id,
            physical_count: physical_count.clone(),
            system_count: system_count.clone(),
            variance: &physical_count - &system_count,
            checked_by,
            status: "pending".to_string(),
            notes,
            created_at: Timestamp::now(),
        })
    }

    pub fn approve(&mut self, checked_by: Option<Uuid>) -> Result<(), StockOpnameError> {
        if self.status != "pending" {
            return Err(StockOpnameError::AlreadyApproved);
        }
        self.status = "approved".to_string();
        self.checked_by = checked_by.or(self.checked_by);
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StockOpnameError {
    #[error("jumlah hitung tidak valid")]
    InvalidCount,
    #[error("stok opname sudah disetujui")]
    AlreadyApproved,
}
