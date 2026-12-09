use crate::domain::production_batch::ProductionBatch;
use crate::ports::production_batch_repository::ProductionBatchRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetProductionBatchQuery {
    pub id: Uuid,
}
pub struct GetProductionBatchHandler<'a> {
    repo: &'a dyn ProductionBatchRepository,
}
impl<'a> GetProductionBatchHandler<'a> {
    pub fn new(repo: &'a dyn ProductionBatchRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: GetProductionBatchQuery,
    ) -> Result<ProductionBatch, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("production batch tidak ditemukan"))
    }
}
