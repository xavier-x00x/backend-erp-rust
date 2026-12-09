use crate::domain::goods_receipt_item::GoodsReceiptItem;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait GoodsReceiptItemRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<GoodsReceiptItem>, AppError>;
    async fn list(
        &self,
        goods_receipt_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<GoodsReceiptItem>, AppError>;
    async fn create(&self, item: &GoodsReceiptItem) -> Result<(), AppError>;
}
