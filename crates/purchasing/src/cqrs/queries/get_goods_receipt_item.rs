use crate::domain::goods_receipt_item::GoodsReceiptItem;
use crate::ports::goods_receipt_item_repository::GoodsReceiptItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetGoodsReceiptItemQuery {
    pub id: Uuid,
}

pub struct GetGoodsReceiptItemHandler<'a> {
    repo: &'a dyn GoodsReceiptItemRepository,
}

impl<'a> GetGoodsReceiptItemHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetGoodsReceiptItemQuery,
    ) -> Result<GoodsReceiptItem, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("baris penerimaan barang tidak ditemukan"))
    }
}
