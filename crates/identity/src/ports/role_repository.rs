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

    /// Mengganti seluruh pemetaan `role_permissions` milik satu role.
    ///
    /// Harus atomik: bila ada kode permission yang tidak dikenal, tidak boleh
    /// ada perubahan tersimpan.
    async fn set_role_permissions(&self, role_id: Uuid, codes: &[String]) -> Result<(), AppError>;

    /// Semua permission, diurutkan berdasarkan kode.
    async fn list_permissions(&self) -> Result<Vec<Permission>, AppError>;

    /// Menyimpan permission baru. `Conflict` bila nama atau kodenya sudah ada.
    async fn create_permission(&self, permission: &Permission) -> Result<(), AppError>;
}
