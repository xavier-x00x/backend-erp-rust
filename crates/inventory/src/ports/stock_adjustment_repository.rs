use crate::domain::stock_adjustment::StockAdjustment;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockAdjustmentRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockAdjustment>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockAdjustment>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
    async fn create(&self, item: &StockAdjustment) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
