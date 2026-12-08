use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeleteStockAdjustmentCommand {
    pub id: Uuid,
}
pub struct DeleteStockAdjustmentHandler<'a> {
    repo: &'a dyn StockAdjustmentRepository,
}
impl<'a> DeleteStockAdjustmentHandler<'a> {
    pub fn new(repo: &'a dyn StockAdjustmentRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeleteStockAdjustmentCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
