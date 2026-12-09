use crate::domain::goods_receipt::GoodsReceipt;
use crate::ports::goods_receipt_repository::GoodsReceiptRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetGoodsReceiptQuery {
    pub id: Uuid,
}

pub struct GetGoodsReceiptHandler<'a> {
    repo: &'a dyn GoodsReceiptRepository,
}

impl<'a> GetGoodsReceiptHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetGoodsReceiptQuery) -> Result<GoodsReceipt, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("penerimaan barang tidak ditemukan"))
    }
}
