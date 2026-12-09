use crate::domain::purchase_invoice_item::PurchaseInvoiceItem;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchaseInvoiceItemRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseInvoiceItem>, AppError>;
    async fn list(
        &self,
        purchase_invoice_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseInvoiceItem>, AppError>;
    async fn create(&self, item: &PurchaseInvoiceItem) -> Result<(), AppError>;
}
