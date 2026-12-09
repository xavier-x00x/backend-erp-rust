use crate::domain::goods_receipt_item::GoodsReceiptItem;
use crate::ports::goods_receipt_item_repository::GoodsReceiptItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListGoodsReceiptItemsQuery {
    pub goods_receipt_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListGoodsReceiptItemsHandler<'a> {
    repo: &'a dyn GoodsReceiptItemRepository,
}

impl<'a> ListGoodsReceiptItemsHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListGoodsReceiptItemsQuery,
    ) -> Result<Vec<GoodsReceiptItem>, AppError> {
        self.repo
            .list(query.goods_receipt_id, query.limit, query.offset)
            .await
    }
}
