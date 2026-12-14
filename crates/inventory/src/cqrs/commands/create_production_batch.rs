use crate::domain::production_batch::ProductionBatch;
use crate::ports::production_batch_repository::ProductionBatchRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateProductionBatchCommand {
    pub product_id: Uuid,
    pub batch_number: String,
    pub quantity_planned: BigDecimal,
    pub quantity_produced: BigDecimal,
    pub start_date: Option<jiff::Timestamp>,
    pub end_date: Option<jiff::Timestamp>,
    pub work_center_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
}
pub struct CreateProductionBatchHandler<'a> {
    repo: &'a dyn ProductionBatchRepository,
}
impl<'a> CreateProductionBatchHandler<'a> {
    pub fn new(repo: &'a dyn ProductionBatchRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateProductionBatchCommand,
    ) -> Result<ProductionBatch, AppError> {
        let item = ProductionBatch::new(
            cmd.product_id,
            cmd.batch_number,
            cmd.quantity_planned,
            cmd.quantity_produced,
            cmd.start_date,
            cmd.end_date,
            cmd.work_center_id,
            cmd.warehouse_id,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
