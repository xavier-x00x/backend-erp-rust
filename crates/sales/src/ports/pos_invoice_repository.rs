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
    /// Invoice beserta barisnya di dalam transaksi pemanggil, baris invoice
    /// dikunci agar dua retur bersamaan tidak melebihi jumlah yang dibeli.
    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<(PosInvoice, Vec<PosInvoiceItem>)>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosInvoice>, AppError>;
    /// Daftar invoice pada satu sesi kasir.
    async fn list_by_session(&self, session_id: Uuid) -> Result<Vec<PosInvoice>, AppError>;
    /// Tandai invoice sebagai void beserta jejak auditnya.
    async fn mark_void(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        voided_by_id: Uuid,
        void_reason: &str,
        voided_at: jiff::Timestamp,
    ) -> Result<(), AppError>;
    /// Simpan invoice dan barisnya di dalam transaksi pemanggil.
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice: &PosInvoice,
        items: &[PosInvoiceItem],
    ) -> Result<(), AppError>;
}
