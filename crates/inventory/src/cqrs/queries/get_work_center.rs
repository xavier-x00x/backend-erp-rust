use crate::domain::work_center::WorkCenter;
use crate::ports::work_center_repository::WorkCenterRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetWorkCenterQuery {
    pub id: Uuid,
}
pub struct GetWorkCenterHandler<'a> {
    repo: &'a dyn WorkCenterRepository,
}
impl<'a> GetWorkCenterHandler<'a> {
    pub fn new(repo: &'a dyn WorkCenterRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetWorkCenterQuery) -> Result<WorkCenter, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("work center tidak ditemukan"))
    }
}
