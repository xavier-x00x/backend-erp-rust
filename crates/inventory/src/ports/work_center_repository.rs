use crate::domain::work_center::WorkCenter;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait WorkCenterRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WorkCenter>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<WorkCenter>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<WorkCenter>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
    async fn create(&self, work_center: &WorkCenter) -> Result<(), AppError>;
    async fn update(&self, work_center: &WorkCenter) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
