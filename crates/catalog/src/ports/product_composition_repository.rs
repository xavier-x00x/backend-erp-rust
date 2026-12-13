//! Kontrak penyimpanan komposisi produk (BOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::product_composition::ProductComposition;

/// Operasi persistence yang dibutuhkan modul catalog untuk BOM.
#[async_trait::async_trait]
pub trait ProductCompositionRepository: Send + Sync {
    /// Mengembalikan `None` jika komposisi tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductComposition>, AppError>;

    /// Mengambil satu halaman komposisi, opsional filter produk/komponen.
    async fn list(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductComposition>, AppError>;

    /// Total baris sesuai filter.
    async fn count(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
    ) -> Result<u64, AppError>;

    /// Menyimpan komposisi baru. ID sudah dibuat domain.
    async fn create(&self, composition: &ProductComposition) -> Result<(), AppError>;

    /// Memperbarui komposisi. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, composition: &ProductComposition) -> Result<(), AppError>;

    /// Menghapus komposisi. Mengembalikan `NotFound` bila ID tidak ada.
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
