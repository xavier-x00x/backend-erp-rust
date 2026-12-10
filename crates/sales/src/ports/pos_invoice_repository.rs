use crate::domain::pos_invoice::{PosInvoice, PosInvoiceItem};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PosInvoiceRepository: Send + Sync {
    /// Invoice beserta barisnya; `None` bila tidak ada.
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<(PosInvoice, Vec<PosInvoiceItem>)>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosInvoice>, AppError>;
    /// Simpan invoice dan barisnya di dalam transaksi pemanggil.
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice: &PosInvoice,
        items: &[PosInvoiceItem],
    ) -> Result<(), AppError>;
}
