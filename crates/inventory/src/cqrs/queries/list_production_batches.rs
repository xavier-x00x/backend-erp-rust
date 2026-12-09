use crate::domain::production_batch::ProductionBatch;
use crate::ports::production_batch_repository::ProductionBatchRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListProductionBatchesQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListProductionBatchesHandler<'a> {
    repo: &'a dyn ProductionBatchRepository,
}
impl<'a> ListProductionBatchesHandler<'a> {
    pub fn new(repo: &'a dyn ProductionBatchRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListProductionBatchesQuery,
    ) -> Result<Vec<ProductionBatch>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
