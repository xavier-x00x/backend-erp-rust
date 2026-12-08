//! Kontrak penyimpanan brand.
//!
//! Trait ini ditulis dari sudut pandang domain, bukan SQL. Implementasi sqlx
//! ada di `infrastructure`, implementasi palsu untuk test ada di
//! [`crate::ports::testing`].

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::brand::Brand;

/// Operasi persistence yang dibutuhkan modul catalog untuk brand.
#[async_trait::async_trait]
pub trait BrandRepository: Send + Sync {
    /// Mengembalikan `None` jika brand tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Brand>, AppError>;

    /// Mencari brand berdasarkan nama. Perbandingan mengikuti collation
    /// `utf8mb4_0900_ai_ci`, jadi `Kopi` dan `kopi` dianggap sama; inilah yang
    /// dijaga unique index `uq_brands_name`.
    async fn find_by_name(&self, name: &str) -> Result<Option<Brand>, AppError>;

    /// Mengambil satu halaman brand, diurutkan berdasarkan nama.
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Brand>, AppError>;

    /// Total baris untuk meta paginasi.
    async fn count(&self) -> Result<u64, AppError>;

    /// Menyimpan brand baru. ID sudah dibuat domain.
    async fn create(&self, brand: &Brand) -> Result<(), AppError>;

    /// Memperbarui brand. Mengembalikan `NotFound` bila ID tidak ada.
    async fn update(&self, brand: &Brand) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
