use crate::domain::warehouse::Warehouse;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait WarehouseRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Warehouse>, AppError>;
    async fn list_by_store(&self, store_id: Uuid) -> Result<Vec<Warehouse>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
    async fn create(&self, warehouse: &Warehouse) -> Result<(), AppError>;
    async fn update(&self, warehouse: &Warehouse) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
