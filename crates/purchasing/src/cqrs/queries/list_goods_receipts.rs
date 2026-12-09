use crate::domain::goods_receipt::GoodsReceipt;
use crate::ports::goods_receipt_repository::GoodsReceiptRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListGoodsReceiptsQuery {
    pub purchase_order_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListGoodsReceiptsHandler<'a> {
    repo: &'a dyn GoodsReceiptRepository,
}

impl<'a> ListGoodsReceiptsHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListGoodsReceiptsQuery,
    ) -> Result<Vec<GoodsReceipt>, AppError> {
        self.repo
            .list(query.purchase_order_id, query.limit, query.offset)
            .await
    }
}
