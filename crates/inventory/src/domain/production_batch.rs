use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_BATCH_NUMBER_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionBatch {
    pub id: Uuid,
    pub product_id: Uuid,
    pub batch_number: String,
    pub quantity_planned: i32,
    pub quantity_produced: i32,
    pub start_date: Option<Timestamp>,
    pub end_date: Option<Timestamp>,
    pub status: String,
    pub work_center_id: Option<Uuid>,
    pub created_at: Timestamp,
}

impl ProductionBatch {
    pub fn new(
        product_id: Uuid,
        batch_number: impl Into<String>,
        quantity_planned: i32,
        quantity_produced: i32,
        start_date: Option<Timestamp>,
        end_date: Option<Timestamp>,
        work_center_id: Option<Uuid>,
    ) -> Result<Self, ProductionBatchError> {
        let batch_number = batch_number.into().trim().to_string();
        if batch_number.is_empty() || batch_number.chars().count() > MAX_BATCH_NUMBER_LEN {
            return Err(ProductionBatchError::InvalidBatchNumber);
        }
        if quantity_planned <= 0 {
            return Err(ProductionBatchError::InvalidQuantityPlanned);
        }
        if quantity_produced < 0 {
            return Err(ProductionBatchError::InvalidQuantityProduced);
        }
        Ok(Self {
            id: Uuid::now_v7(),
            product_id,
            batch_number,
            quantity_planned,
            quantity_produced,
            start_date,
            end_date,
            status: "planned".to_string(),
            work_center_id,
            created_at: Timestamp::now(),
        })
    }

    pub fn set_status(&mut self, status: &str) -> Result<(), ProductionBatchError> {
        let allowed = match self.status.as_str() {
            "planned" => status == "in_progress" || status == "completed",
            "in_progress" => status == "completed",
            _ => false,
        };
        if !allowed {
            return Err(ProductionBatchError::InvalidStatusTransition);
        }
        self.status = status.to_string();
        if status == "completed" && self.end_date.is_none() {
            self.end_date = Some(Timestamp::now());
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProductionBatchError {
    #[error("nomor batch tidak valid")]
    InvalidBatchNumber,
    #[error("kuantitas rencana harus lebih dari nol")]
    InvalidQuantityPlanned,
    #[error("kuantitas diproduksi tidak valid")]
    InvalidQuantityProduced,
    #[error("transisi status tidak valid")]
    InvalidStatusTransition,
}
