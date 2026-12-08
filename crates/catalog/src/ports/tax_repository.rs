//! Kontrak penyimpanan pajak.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::tax::Tax;

/// Operasi persistence yang dibutuhkan modul catalog untuk pajak.
#[async_trait::async_trait]
pub trait TaxRepository: Send + Sync {
    /// Mengembalikan `None` jika pajak tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Tax>, AppError>;

    /// Mencari pajak berdasarkan kode.
    async fn find_by_code(&self, code: &str) -> Result<Option<Tax>, AppError>;

    /// Mengambil satu halaman pajak, diurutkan berdasarkan nama.
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Tax>, AppError>;

    /// Total baris untuk meta paginasi.
    async fn count(&self) -> Result<u64, AppError>;

    /// Menyimpan pajak baru. ID sudah dibuat domain.
    async fn create(&self, tax: &Tax) -> Result<(), AppError>;

    /// Memperbarui pajak. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, tax: &Tax) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
