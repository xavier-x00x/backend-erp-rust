use crate::domain::point_exclusion::PointExclusion;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PointExclusionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PointExclusion>, AppError>;
    async fn list(
        &self,
        store_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PointExclusion>, AppError>;
    async fn create(&self, pe: &PointExclusion) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
