//! Kontrak penyimpanan proposal maker-checker.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::proposal::Proposal;

/// Filter daftar proposal. `None` berarti kolom itu tidak memfilter apa pun.
#[derive(Debug, Clone, Default)]
pub struct ProposalFilter {
    pub entity_type: Option<String>,
    pub status: Option<String>,
    /// Dicocokkan sebagai `LIKE %nilai%` pada `reference_number`.
    pub reference_number: Option<String>,
}

/// Operasi persistence proposal beserta itemnya.
#[async_trait::async_trait]
pub trait ProposalRepository: Send + Sync {
    /// Menyimpan proposal dan seluruh itemnya dalam satu transaksi.
    async fn create(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        proposal: &Proposal,
    ) -> Result<(), AppError>;

    /// Mengembalikan `None` jika proposal tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Proposal>, AppError>;

    /// Menyimpan status dan data review. `NotFound` bila ID tidak ada.
    async fn update_review(&self, proposal: &Proposal) -> Result<(), AppError>;

    /// Satu halaman proposal, terbaru lebih dulu.
    async fn list(
        &self,
        filter: &ProposalFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Proposal>, AppError>;

    /// Total baris setelah filter, untuk `meta` paginasi.
    async fn count(&self, filter: &ProposalFilter) -> Result<u64, AppError>;
}
