use crate::domain::work_center::WorkCenter;
use crate::ports::work_center_repository::WorkCenterRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListWorkCentersQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListWorkCentersHandler<'a> {
    repo: &'a dyn WorkCenterRepository,
}
impl<'a> ListWorkCentersHandler<'a> {
    pub fn new(repo: &'a dyn WorkCenterRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: ListWorkCentersQuery) -> Result<Vec<WorkCenter>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
