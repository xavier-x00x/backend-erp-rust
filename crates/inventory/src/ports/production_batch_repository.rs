use crate::domain::production_batch::ProductionBatch;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ProductionBatchRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError>;
    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError>;
}
