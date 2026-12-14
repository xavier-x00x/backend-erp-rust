use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

pub const MAX_BATCH_NUMBER_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub struct ProductionBatchOutput {
    pub id: Uuid,
    pub batch_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub planned_qty: BigDecimal,
    pub actual_qty: BigDecimal,
    pub uom_id: Uuid,
    pub uom_code: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProductionBatch {
    pub id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Option<Uuid>,
    pub batch_number: String,
    pub quantity_planned: BigDecimal,
    pub quantity_produced: BigDecimal,
    pub start_date: Option<Timestamp>,
    pub end_date: Option<Timestamp>,
    pub status: String,
    pub work_center_id: Option<Uuid>,
    pub notes: Option<String>,
    pub outputs: Vec<ProductionBatchOutput>,
    pub created_at: Timestamp,
}

impl ProductionBatch {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        product_id: Uuid,
        batch_number: impl Into<String>,
        quantity_planned: BigDecimal,
        quantity_produced: BigDecimal,
        start_date: Option<Timestamp>,
        end_date: Option<Timestamp>,
        work_center_id: Option<Uuid>,
        warehouse_id: Option<Uuid>,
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
            warehouse_id,
            batch_number,
            quantity_planned,
            quantity_produced,
            start_date,
            end_date,
            status: "planned".to_string(),
            work_center_id,
            notes: None,
            outputs: Vec::new(),
            created_at: Timestamp::now(),
        })
    }

    /// Buat satu batch dengan beberapa output, seperti alur approve Go.
    pub fn new_with_outputs(
        batch_number: impl Into<String>,
        warehouse_id: Uuid,
        work_center_id: Uuid,
        notes: Option<String>,
        outputs: Vec<ProductionBatchOutput>,
        now: Timestamp,
    ) -> Result<Self, ProductionBatchError> {
        let batch_number = batch_number.into().trim().to_string();
        if batch_number.is_empty() || batch_number.chars().count() > MAX_BATCH_NUMBER_LEN {
            return Err(ProductionBatchError::InvalidBatchNumber);
        }
        if outputs.is_empty() {
            return Err(ProductionBatchError::InvalidQuantityPlanned);
        }

        let mut total = BigDecimal::from(0);
        for output in &outputs {
            if output.planned_qty <= 0 {
                return Err(ProductionBatchError::InvalidQuantityPlanned);
            }
            total += output.planned_qty.clone();
        }
        let quantity_planned = total.with_scale_round(3, bigdecimal::RoundingMode::HalfUp);
        if quantity_planned <= 0 {
            return Err(ProductionBatchError::InvalidQuantityPlanned);
        }

        let batch_id = Uuid::now_v7();
        let product_id = outputs[0].product_id;
        let outputs = outputs
            .into_iter()
            .map(|mut output| {
                output.id = Uuid::now_v7();
                output.batch_id = batch_id;
                output
            })
            .collect();

        Ok(Self {
            id: batch_id,
            product_id,
            warehouse_id: Some(warehouse_id),
            batch_number,
            quantity_planned,
            quantity_produced: BigDecimal::from(0),
            start_date: Some(now),
            end_date: None,
            status: "planned".to_string(),
            work_center_id: Some(work_center_id),
            notes,
            outputs,
            created_at: now,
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
