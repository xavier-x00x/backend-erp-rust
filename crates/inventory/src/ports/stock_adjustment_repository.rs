use crate::domain::stock_adjustment::StockAdjustment;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockAdjustmentRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockAdjustment>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockAdjustment>, AppError>;
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &StockAdjustment,
    ) -> Result<(), AppError>;
}
