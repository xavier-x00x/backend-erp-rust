use crate::domain::account_mapping::AccountMapping;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait AccountMappingRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<AccountMapping>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<AccountMapping>, AppError>;
    async fn create(&self, item: &AccountMapping) -> Result<(), AppError>;
}
