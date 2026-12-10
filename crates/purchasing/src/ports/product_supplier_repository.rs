use crate::domain::product_supplier::ProductSupplier;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ProductSupplierRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductSupplier>, AppError>;
    async fn list(
        &self,
        product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductSupplier>, AppError>;
    async fn create(&self, item: &ProductSupplier) -> Result<(), AppError>;
    async fn update(&self, item: &ProductSupplier) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
