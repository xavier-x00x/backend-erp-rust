use crate::domain::promotion::Promotion;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Promotion>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Promotion>, AppError>;
    async fn list(
        &self,
        search: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Promotion>, AppError>;
    async fn create(&self, promotion: &Promotion) -> Result<(), AppError>;
    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        promotion: &Promotion,
    ) -> Result<(), AppError>;

    async fn increment_times_used(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<bool, AppError>;

    async fn lock(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
