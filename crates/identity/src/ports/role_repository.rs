//! Kontrak penyimpanan role dan permission.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::role::{Permission, Role};

/// Operasi persistence role, permission, dan pemetaannya.
#[async_trait::async_trait]
pub trait RoleRepository: Send + Sync {
    /// Semua role beserta kode permission-nya, diurutkan berdasarkan nama.
    async fn list_roles(&self) -> Result<Vec<Role>, AppError>;

    /// Satu role beserta kode permission-nya.
    async fn find_role_by_id(&self, id: Uuid) -> Result<Option<Role>, AppError>;

    /// Menyimpan role baru. `Conflict` bila namanya sudah ada.
    async fn create_role(&self, role: &Role) -> Result<(), AppError>;

    /// Mengganti nama dan deskripsi role. `Conflict` bila nama sudah dipakai
    /// role lain, atau bila nama diganti sementara masih ada user yang memakai
    /// nama lama. `NotFound` bila role tidak ada atau sudah dihapus.
    async fn update_role(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        role: &Role,
    ) -> Result<(), AppError>;

    /// Menandai role terhapus (`deleted_at`) dan membuang pemetaannya.
    /// `Conflict` bila masih ada user yang memakai role ini. Idempoten:
    /// menghapus role yang sudah terhapus tetap `Ok`; `NotFound` hanya bila
    /// ID tidak pernah ada.
    async fn delete_role(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError>;

    /// Mengganti seluruh pemetaan `role_permissions` milik satu role.
    ///
    /// Harus atomik: bila ada kode permission yang tidak dikenal, tidak boleh
    /// ada perubahan tersimpan.
    async fn set_role_permissions(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        role_id: Uuid,
        codes: &[String],
    ) -> Result<(), AppError>;

    /// Semua permission, diurutkan berdasarkan kode.
    async fn list_permissions(&self) -> Result<Vec<Permission>, AppError>;

    /// Satu permission yang belum dihapus.
    async fn find_permission_by_id(&self, id: Uuid) -> Result<Option<Permission>, AppError>;

    /// Menyimpan permission baru. `Conflict` bila nama atau kodenya sudah ada.
    async fn create_permission(&self, permission: &Permission) -> Result<(), AppError>;

    /// Mengganti nama, kode, dan deskripsi permission. `Conflict` bila nama
    /// atau kode sudah dipakai permission lain, `NotFound` bila permission
    /// tidak ada atau sudah dihapus.
    async fn update_permission(&self, permission: &Permission) -> Result<(), AppError>;

    /// Menandai permission terhapus (`deleted_at`) dan membuang pemetaannya.
    /// Idempoten: menghapus permission yang sudah terhapus tetap `Ok`;
    /// `NotFound` hanya bila ID tidak pernah ada.
    async fn delete_permission(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<(), AppError>;
}
