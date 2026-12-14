//! Command untuk mengubah nama dan deskripsi role.

use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

use crate::ports::role_repository::RoleRepository;

/// Niat mengganti nama dan deskripsi satu role.
pub struct UpdateRoleCommand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

/// Penanganan command ubah role.
pub struct UpdateRoleHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> UpdateRoleHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; presentation mengambil ulang lewat query.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: UpdateRoleCommand,
    ) -> Result<(), AppError> {
        let mut role = self
            .repo
            .find_role_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("role tidak ditemukan"))?;

        role.update(cmd.name, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update_role(uow, &role).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::role::Role, ports::testing::FakeRoleRepository};

    #[tokio::test]
    async fn update_role_mengganti_nama_dan_deskripsi() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let role = Role::new("kasir", None).expect("role valid");
        repo.seed_role(role.clone());

        UpdateRoleHandler::new(&repo)
            .handle(
                &mut uow,
                UpdateRoleCommand {
                    id: role.id,
                    name: "  supervisor ".into(),
                    description: Some("pengawas toko".into()),
                },
            )
            .await
            .expect("update sukses");

        let tersimpan = repo
            .find_role_by_id(role.id)
            .await
            .expect("query sukses")
            .expect("role harus ada");
        assert_eq!(tersimpan.name, "supervisor");
        assert_eq!(tersimpan.description.as_deref(), Some("pengawas toko"));
    }

    #[tokio::test]
    async fn update_role_menolak_nama_kosong() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let role = Role::new("kasir", None).expect("role valid");
        repo.seed_role(role.clone());

        let err = UpdateRoleHandler::new(&repo)
            .handle(
                &mut uow,
                UpdateRoleCommand {
                    id: role.id,
                    name: "   ".into(),
                    description: None,
                },
            )
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn update_role_menolak_nama_duplikat() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let kasir = Role::new("kasir", None).expect("role valid");
        repo.seed_role(kasir.clone());
        repo.seed_role(Role::new("admin", None).expect("role valid"));

        let err = UpdateRoleHandler::new(&repo)
            .handle(
                &mut uow,
                UpdateRoleCommand {
                    id: kasir.id,
                    name: "admin".into(),
                    description: None,
                },
            )
            .await
            .expect_err("nama sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_role_mengembalikan_not_found() {
        let repo = FakeRoleRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        let err = UpdateRoleHandler::new(&repo)
            .handle(
                &mut uow,
                UpdateRoleCommand {
                    id: Uuid::now_v7(),
                    name: "kasir".into(),
                    description: None,
                },
            )
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
