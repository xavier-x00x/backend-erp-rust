use crate::domain::purchase_order_item::PurchaseOrderItem;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchaseOrderItemRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrderItem>, AppError>;
    async fn list(
        &self,
        purchase_order_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseOrderItem>, AppError>;
    async fn create(&self, item: &PurchaseOrderItem) -> Result<(), AppError>;
}
