//! Command mengganti seluruh permission milik satu role.

use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

use crate::{domain::role::normalize_codes, ports::role_repository::RoleRepository};

/// Niat menetapkan daftar kode permission untuk satu role.
pub struct SetRolePermissionsCommand {
    pub role_id: Uuid,
    /// Daftar kode penuh pengganti; daftar kosong berarti role tanpa permission.
    pub permission_codes: Vec<String>,
}

/// Penanganan command set permission role.
pub struct SetRolePermissionsHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> SetRolePermissionsHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Daftar kode dinormalisasi (trim, huruf kecil, dedup) karena
    /// `role_permissions` memakai primary key gabungan.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: SetRolePermissionsCommand,
    ) -> Result<(), AppError> {
        if self.repo.find_role_by_id(cmd.role_id).await?.is_none() {
            return Err(AppError::not_found("role tidak ditemukan"));
        }

        let codes = normalize_codes(&cmd.permission_codes);
        self.repo
            .set_role_permissions(uow, cmd.role_id, &codes)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::role::{Permission, Role},
        ports::testing::FakeRoleRepository,
    };

    async fn siapkan() -> (FakeRoleRepository, Uuid) {
        let repo = FakeRoleRepository::new();
        let role = Role::new("kasir", None).expect("role valid");
        repo.seed_role(role.clone());
        repo.seed_permission(
            Permission::new("Baca user", "identity.user.read", None).expect("permission valid"),
        );
        repo.seed_permission(
            Permission::new("Kelola user", "identity.user.manage", None).expect("permission valid"),
        );

        (repo, role.id)
    }

    #[tokio::test]
    async fn set_permission_mengganti_daftar_lama() {
        let (repo, role_id) = siapkan().await;
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        SetRolePermissionsHandler::new(&repo)
            .handle(
                &mut uow,
                SetRolePermissionsCommand {
                    role_id,
                    permission_codes: vec![
                        " identity.user.read ".into(),
                        "IDENTITY.USER.READ".into(),
                    ],
                },
            )
            .await
            .expect("set permission sukses");

        let role = repo
            .find_role_by_id(role_id)
            .await
            .expect("query sukses")
            .expect("role harus ada");
        assert_eq!(role.permissions, vec!["identity.user.read".to_string()]);
    }

    #[tokio::test]
    async fn set_permission_menolak_kode_tidak_dikenal() {
        let (repo, role_id) = siapkan().await;
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        let err = SetRolePermissionsHandler::new(&repo)
            .handle(
                &mut uow,
                SetRolePermissionsCommand {
                    role_id,
                    permission_codes: vec!["tidak.ada".into()],
                },
            )
            .await
            .expect_err("kode tidak dikenal harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn set_permission_menolak_role_tidak_ada() {
        let (repo, _) = siapkan().await;
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;

        let err = SetRolePermissionsHandler::new(&repo)
            .handle(
                &mut uow,
                SetRolePermissionsCommand {
                    role_id: Uuid::now_v7(),
                    permission_codes: Vec::new(),
                },
            )
            .await
            .expect_err("role tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
