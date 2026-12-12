//! Command menghapus permission (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::role_repository::RoleRepository;

/// Niat menghapus satu permission.
pub struct DeletePermissionCommand {
    pub id: Uuid,
}

/// Penanganan command hapus permission.
pub struct DeletePermissionHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> DeletePermissionHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Permission tidak dihapus fisik; kolom `deleted_at` diisi dan pemetaan
    /// `role_permissions`-nya dibuang agar akses langsung hilang.
    pub async fn handle(&self, cmd: DeletePermissionCommand) -> Result<(), AppError> {
        if self.repo.find_permission_by_id(cmd.id).await?.is_none() {
            return Err(AppError::not_found("permission tidak ditemukan"));
        }

        self.repo.delete_permission(cmd.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::role::Permission, ports::testing::FakeRoleRepository};

    #[tokio::test]
    async fn delete_permission_menghapus_permission() {
        let repo = FakeRoleRepository::new();
        let permission = Permission::new("Baca user", "identity.user.read", None).expect("valid");
        repo.seed_permission(permission.clone());

        DeletePermissionHandler::new(&repo)
            .handle(DeletePermissionCommand {
                id: permission.id,
            })
            .await
            .expect("hapus sukses");

        assert!(
            repo.find_permission_by_id(permission.id)
                .await
                .expect("query sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_permission_mengembalikan_not_found() {
        let repo = FakeRoleRepository::new();

        let err = DeletePermissionHandler::new(&repo)
            .handle(DeletePermissionCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
