//! Kontrak nomor urut dokumen per prefix dan periode.

use shared::error::AppError;

/// Penerbit nomor urut berikutnya.
#[async_trait::async_trait]
pub trait NumberSequenceRepository: Send + Sync {
    /// Mengambil nomor berikutnya untuk `prefix` + `period` (YYMM).
    ///
    /// Baris dibuat dengan nilai 1 bila belum ada. Harus aman dipanggil dua
    /// request bersamaan: nilai diambil lewat satu pernyataan atomik.
    async fn next_number(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        prefix: &str,
        period: &str,
    ) -> Result<i32, AppError>;
}
