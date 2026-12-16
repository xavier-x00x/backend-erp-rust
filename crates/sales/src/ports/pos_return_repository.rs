use crate::domain::pos_return::{PosReturn, PosReturnItem};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PosReturnRepository: Send + Sync {
    /// Retur beserta barisnya; `None` bila tidak ada.
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<(PosReturn, Vec<PosReturnItem>)>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosReturn>, AppError>;
    /// Daftar retur pada satu sesi kasir.
    async fn list_by_session(&self, session_id: Uuid) -> Result<Vec<PosReturn>, AppError>;
    /// Daftar retur (beserta barisnya) untuk satu invoice.
    async fn list_by_invoice(
        &self,
        invoice_id: Uuid,
    ) -> Result<Vec<(PosReturn, Vec<PosReturnItem>)>, AppError>;
    /// Jumlah yang sudah diretur untuk satu produk pada satu invoice.
    async fn returned_quantity(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
        product_id: Uuid,
    ) -> Result<BigDecimal, AppError>;
    /// Benar bila invoice sudah punya retur, berapa pun nominal refundnya.
    async fn has_return(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
    ) -> Result<bool, AppError>;
    /// Jumlah refund yang sudah pernah diretur untuk satu invoice.
    async fn returned_total(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
    ) -> Result<BigDecimal, AppError>;
    /// Simpan retur dan barisnya di dalam transaksi pemanggil.
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        pos_return: &PosReturn,
        items: &[PosReturnItem],
    ) -> Result<(), AppError>;
}
