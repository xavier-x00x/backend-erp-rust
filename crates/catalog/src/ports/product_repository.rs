//! Kontrak penyimpanan produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::product::Product;

/// Filter untuk daftar produk.
#[derive(Debug, Clone, Default)]
pub struct ProductFilter {
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub is_active: Option<bool>,
    /// Pencarian prefix pada `sku` atau `name`.
    pub search: Option<String>,
}

/// Operasi persistence yang dibutuhkan modul catalog untuk produk.
#[async_trait::async_trait]
pub trait ProductRepository: Send + Sync {
    /// Mengembalikan `None` jika produk tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError>;

    /// Mencari produk berdasarkan SKU.
    async fn find_by_sku(&self, sku: &str) -> Result<Option<Product>, AppError>;

    /// Mengambil satu halaman produk sesuai filter.
    async fn list(
        &self,
        filter: &ProductFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Product>, AppError>;

    /// Total baris sesuai filter.
    async fn count(&self, filter: &ProductFilter) -> Result<u64, AppError>;

    /// Menyimpan produk baru. ID sudah dibuat domain.
    async fn create(&self, product: &Product) -> Result<(), AppError>;

    /// Memperbarui produk. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, product: &Product) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
