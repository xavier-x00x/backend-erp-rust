use crate::domain::{journal_entry::JournalEntry, journal_entry_line::JournalEntryLine};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Penulisan jurnal dan pencarian akun. Menerima unit kerja agar ikut transaksi pemanggil.
#[async_trait::async_trait]
pub trait JournalPostingRepository: Send + Sync {
    async fn post_entry(
        &self,
        uow: &mut UnitOfWork<'_>,
        entry: &JournalEntry,
        lines: &[JournalEntryLine],
    ) -> Result<(), AppError>;

    async fn find_account_id_by_code(
        &self,
        uow: &mut UnitOfWork<'_>,
        code: &str,
    ) -> Result<Option<Uuid>, AppError>;
}
