//! Command menghapus role (`DELETE` pada API).

use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

use crate::ports::role_repository::RoleRepository;

/// Niat menghapus satu role.
pub struct DeleteRoleCommand {
    pub id: Uuid,
}

/// Penanganan command hapus role.
pub struct DeleteRoleHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> DeleteRoleHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Role tidak dihapus fisik; kolom `deleted_at` diisi dan pemetaan
    /// permission-nya dibuang. Menghapus role yang sudah terhapus tetap
    /// sukses; `NotFound` hanya muncul untuk ID yang tidak pernah ada.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: DeleteRoleCommand,
    ) -> Result<(), AppError> {
        self.repo.delete_role(uow, cmd.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::role::Role, ports::testing::FakeRoleRepository};

    #[tokio::test]
    async fn delete_role_menghapus_role() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let role = Role::new("kasir", None).expect("role valid");
        repo.seed_role(role.clone());

        DeleteRoleHandler::new(&repo)
            .handle(&mut uow, DeleteRoleCommand { id: role.id })
            .await
            .expect("hapus sukses");

        assert!(
            repo.find_role_by_id(role.id)
                .await
                .expect("query sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_role_mengembalikan_not_found() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        let err = DeleteRoleHandler::new(&repo)
            .handle(&mut uow, DeleteRoleCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
