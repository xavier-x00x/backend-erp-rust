use crate::domain::{goods_receipt::GoodsReceipt, goods_receipt_item::GoodsReceiptItem};
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait GoodsReceiptRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, AppError>;
    async fn list(
        &self,
        purchase_order_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<GoodsReceipt>, AppError>;
    async fn create(&self, receipt: &GoodsReceipt) -> Result<(), AppError>;

    /// Tulis efek posting dalam satu transaksi: status penerimaan, stok, jurnal.
    async fn post(
        &self,
        receipt: &GoodsReceipt,
        items: &[GoodsReceiptItem],
    ) -> Result<(), AppError>;
}
