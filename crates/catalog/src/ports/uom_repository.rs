//! Kontrak penyimpanan satuan (UOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::uom::Uom;

/// Operasi persistence yang dibutuhkan modul catalog untuk satuan.
#[async_trait::async_trait]
pub trait UomRepository: Send + Sync {
    /// Mengembalikan `None` jika satuan tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Uom>, AppError>;

    /// Mencari satuan berdasarkan kode. Perbandingan mengikuti collation
    /// `utf8mb4_0900_ai_ci`.
    async fn find_by_code(&self, code: &str) -> Result<Option<Uom>, AppError>;

    /// Mengambil satu halaman satuan, diurutkan berdasarkan nama.
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Uom>, AppError>;

    /// Total baris untuk meta paginasi.
    async fn count(&self) -> Result<u64, AppError>;

    /// Menyimpan satuan baru. ID sudah dibuat domain.
    async fn create(&self, uom: &Uom) -> Result<(), AppError>;

    /// Memperbarui satuan. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, uom: &Uom) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
