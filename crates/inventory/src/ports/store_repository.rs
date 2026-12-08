use crate::domain::store::Store;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StoreRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Store>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Store>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Store>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
    async fn create(&self, store: &Store) -> Result<(), AppError>;
    async fn update(&self, store: &Store) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
