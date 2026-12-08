use crate::domain::stock_disposal::StockDisposal;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockDisposalRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockDisposal>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockDisposal>, AppError>;
    async fn create(&self, item: &StockDisposal) -> Result<(), AppError>;
}
