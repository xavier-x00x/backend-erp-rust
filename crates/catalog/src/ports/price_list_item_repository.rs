//! Kontrak penyimpanan item harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::price_list_item::PriceListItem;

/// Operasi persistence yang dibutuhkan modul catalog untuk item harga.
#[async_trait::async_trait]
pub trait PriceListItemRepository: Send + Sync {
    /// Mengembalikan `None` jika item tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceListItem>, AppError>;

    /// Mengambil satu halaman item, opsional filter daftar harga/produk.
    async fn list(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceListItem>, AppError>;

    /// Total baris sesuai filter.
    async fn count(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
    ) -> Result<u64, AppError>;

    /// Menyimpan item harga baru. ID sudah dibuat domain.
    async fn create(&self, item: &PriceListItem) -> Result<(), AppError>;

    /// Menghapus item harga. Mengembalikan `NotFound` bila ID tidak ada.
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
