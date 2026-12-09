use crate::domain::purchase_order::PurchaseOrder;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchaseOrderRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PurchaseOrder>, AppError>;
    async fn create(&self, order: &PurchaseOrder) -> Result<(), AppError>;

    /// Setujui PO yang masih draft.
    async fn approve(&self, order: &PurchaseOrder) -> Result<(), AppError>;
}
