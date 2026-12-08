use crate::domain::stock_adjustment::StockAdjustment;
use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListStockAdjustmentsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListStockAdjustmentsHandler<'a> {
    repo: &'a dyn StockAdjustmentRepository,
}
impl<'a> ListStockAdjustmentsHandler<'a> {
    pub fn new(repo: &'a dyn StockAdjustmentRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListStockAdjustmentsQuery,
    ) -> Result<Vec<StockAdjustment>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
