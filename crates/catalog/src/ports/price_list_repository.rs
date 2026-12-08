//! Kontrak penyimpanan daftar harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::price_list::PriceList;

/// Operasi persistence yang dibutuhkan modul catalog untuk daftar harga.
#[async_trait::async_trait]
pub trait PriceListRepository: Send + Sync {
    /// Mengembalikan `None` jika daftar harga tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceList>, AppError>;

    /// Mengambil satu halaman daftar harga, opsional filter aktif.
    async fn list(
        &self,
        is_active: Option<bool>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceList>, AppError>;

    /// Total baris sesuai filter.
    async fn count(&self, is_active: Option<bool>) -> Result<u64, AppError>;

    /// Menyimpan daftar harga baru. ID sudah dibuat domain.
    async fn create(&self, price_list: &PriceList) -> Result<(), AppError>;

    /// Memperbarui daftar harga. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, price_list: &PriceList) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
