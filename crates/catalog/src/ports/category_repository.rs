//! Kontrak penyimpanan kategori.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::category::Category;

/// Operasi persistence yang dibutuhkan modul catalog untuk kategori.
#[async_trait::async_trait]
pub trait CategoryRepository: Send + Sync {
    /// Mengembalikan `None` jika kategori tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, AppError>;

    /// Mengambil satu halaman kategori, diurutkan berdasarkan `sort_order`,
    /// lalu nama.
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Category>, AppError>;

    /// Total baris untuk meta paginasi.
    async fn count(&self) -> Result<u64, AppError>;

    /// Menyimpan kategori baru. ID sudah dibuat domain.
    async fn create(&self, category: &Category) -> Result<(), AppError>;

    /// Memperbarui kategori. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, category: &Category) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
