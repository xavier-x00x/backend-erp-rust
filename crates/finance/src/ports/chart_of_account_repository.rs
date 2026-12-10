use crate::domain::chart_of_account::ChartOfAccount;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ChartOfAccountRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ChartOfAccount>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ChartOfAccount>, AppError>;
    async fn create(&self, item: &ChartOfAccount) -> Result<(), AppError>;
    async fn update(&self, item: &ChartOfAccount) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
