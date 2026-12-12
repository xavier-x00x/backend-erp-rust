use crate::domain::supplier_category::SupplierCategory;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait SupplierCategoryRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SupplierCategory>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<SupplierCategory>, AppError>;
    async fn create(&self, category: &SupplierCategory) -> Result<(), AppError>;
    async fn update(&self, category: &SupplierCategory) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
