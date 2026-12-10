use crate::domain::supplier::Supplier;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait SupplierRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Supplier>, AppError>;
    async fn create(&self, supplier: &Supplier) -> Result<(), AppError>;
    async fn update(&self, supplier: &Supplier) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
