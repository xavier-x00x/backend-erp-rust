//! Kontrak penyimpanan user.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::user::User;

/// Filter daftar user. `None` berarti kolom itu tidak memfilter apa pun.
#[derive(Debug, Clone, Default)]
pub struct UserFilter {
    pub is_active: Option<bool>,
    pub role: Option<String>,
}

/// Operasi persistence yang dibutuhkan modul identity untuk user.
#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    /// Mengembalikan `None` jika user tidak ada.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError>;

    /// Pencarian saat login. Email sudah dinormalisasi oleh domain.
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError>;

    /// Satu halaman user, diurutkan berdasarkan email.
    async fn list(
        &self,
        filter: &UserFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<User>, AppError>;

    /// Total baris setelah filter, untuk `meta` paginasi.
    async fn count(&self, filter: &UserFilter) -> Result<u64, AppError>;

    /// Menyimpan user baru. Mengembalikan `Conflict` bila email sudah dipakai.
    async fn create(&self, user: &User) -> Result<(), AppError>;

    /// Menyimpan perubahan `full_name`, `role`, dan `updated_at`.
    async fn update_profile(&self, user: &User) -> Result<(), AppError>;

    /// Menyimpan hash password baru beserta `updated_at`.
    async fn update_password(&self, user: &User) -> Result<(), AppError>;

    /// Mengubah status aktif. Mengembalikan `NotFound` bila ID tidak ada.
    /// Menyalakan atau mematikan `is_active`. Idempoten: nilai yang sama
    /// tetap `Ok`; `NotFound` hanya bila ID tidak ada.
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
