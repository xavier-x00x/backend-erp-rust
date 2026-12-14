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

    /// Buat penerimaan bersama barisnya dalam satu transaksi milik pemanggil.
    async fn create_with_items(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        receipt: &GoodsReceipt,
        items: &[GoodsReceiptItem],
    ) -> Result<(), AppError>;

    /// Izinkan penerimaan ini melebihi jumlah pesanan.
    ///
    /// Hanya untuk penerimaan yang belum diposting; `404` bila tidak ada dan
    /// `409` bila sudah diposting.
    async fn approve_over_receive(
        &self,
        id: Uuid,
        approver_id: Uuid,
    ) -> Result<GoodsReceipt, AppError>;

    /// Tulis efek posting dalam transaksi milik pemanggil: status, stok, jurnal.
    async fn post(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        receipt: &GoodsReceipt,
        items: &[GoodsReceiptItem],
    ) -> Result<(), AppError>;
}
