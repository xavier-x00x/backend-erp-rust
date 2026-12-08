use crate::domain::stock_adjustment::StockAdjustment;
use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateStockAdjustmentCommand {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<Uuid>,
    pub notes: Option<String>,
}
pub struct CreateStockAdjustmentHandler<'a> {
    repo: &'a dyn StockAdjustmentRepository,
}
impl<'a> CreateStockAdjustmentHandler<'a> {
    pub fn new(repo: &'a dyn StockAdjustmentRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateStockAdjustmentCommand,
    ) -> Result<StockAdjustment, AppError> {
        let item = StockAdjustment::new(
            cmd.warehouse_id,
            cmd.product_id,
            cmd.quantity,
            cmd.reason,
            cmd.reference_number,
            cmd.adjusted_by,
            cmd.notes,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
