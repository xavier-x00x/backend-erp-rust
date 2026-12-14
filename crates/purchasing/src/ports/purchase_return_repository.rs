use crate::domain::purchase_return::{PurchaseReturn, PurchaseReturnItem};
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PurchaseReturnRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseReturn>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PurchaseReturn>, AppError>;
    async fn list_items(
        &self,
        purchase_return_id: Uuid,
    ) -> Result<Vec<PurchaseReturnItem>, AppError>;

    /// Simpan retur beserta barisnya dalam transaksi milik pemanggil.
    async fn create(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        purchase_return: &PurchaseReturn,
        items: &[PurchaseReturnItem],
    ) -> Result<(), AppError>;

    /// Posting retur dalam transaksi milik pemanggil: status, stok, jurnal.
    async fn post(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        purchase_return: &PurchaseReturn,
        items: &[PurchaseReturnItem],
    ) -> Result<(), AppError>;
}
