use crate::domain::stock_opname::StockOpname;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockOpnameRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockOpname>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockOpname>, AppError>;
    async fn create(&self, item: &StockOpname) -> Result<(), AppError>;
}
