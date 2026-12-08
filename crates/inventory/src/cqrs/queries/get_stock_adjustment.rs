use crate::domain::stock_adjustment::StockAdjustment;
use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockAdjustmentQuery {
    pub id: Uuid,
}
pub struct GetStockAdjustmentHandler<'a> {
    repo: &'a dyn StockAdjustmentRepository,
}
impl<'a> GetStockAdjustmentHandler<'a> {
    pub fn new(repo: &'a dyn StockAdjustmentRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: GetStockAdjustmentQuery,
    ) -> Result<StockAdjustment, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("stock adjustment tidak ditemukan"))
    }
}
