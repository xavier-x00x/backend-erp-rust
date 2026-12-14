//! Command menghapus permission (`DELETE` pada API).

use shared::{error::AppError, uow::UnitOfWork};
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
    /// `role_permissions`-nya dibuang agar akses langsung hilang. Menghapus
    /// permission yang sudah terhapus tetap sukses; `NotFound` hanya untuk ID
    /// yang tidak pernah ada.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: DeletePermissionCommand,
    ) -> Result<(), AppError> {
        self.repo.delete_permission(uow, cmd.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::role::Permission, ports::testing::FakeRoleRepository};

    #[tokio::test]
    async fn delete_permission_menghapus_permission() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let permission = Permission::new("Baca user", "identity.user.read", None).expect("valid");
        repo.seed_permission(permission.clone());

        DeletePermissionHandler::new(&repo)
            .handle(&mut uow, DeletePermissionCommand { id: permission.id })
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
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        let err = DeletePermissionHandler::new(&repo)
            .handle(&mut uow, DeletePermissionCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
