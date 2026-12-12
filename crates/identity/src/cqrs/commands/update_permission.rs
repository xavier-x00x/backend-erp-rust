//! Command untuk mengubah permission.

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::role_repository::RoleRepository;

/// Niat mengganti nama, kode, dan deskripsi satu permission.
pub struct UpdatePermissionCommand {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

/// Penanganan command ubah permission.
pub struct UpdatePermissionHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> UpdatePermissionHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Kode dinormalisasi domain (huruf kecil, tanpa spasi) sebelum disimpan,
    /// sama seperti saat pembuatan.
    pub async fn handle(&self, cmd: UpdatePermissionCommand) -> Result<(), AppError> {
        let mut permission = self
            .repo
            .find_permission_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("permission tidak ditemukan"))?;

        permission
            .update(cmd.name, cmd.code, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update_permission(&permission).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::role::{Permission, Role},
        ports::testing::FakeRoleRepository,
    };

    #[tokio::test]
    async fn update_permission_menormalkan_kode() {
        let repo = FakeRoleRepository::new();
        let permission = Permission::new("Baca user", "identity.user.read", None).expect("valid");
        repo.seed_permission(permission.clone());

        UpdatePermissionHandler::new(&repo)
            .handle(UpdatePermissionCommand {
                id: permission.id,
                name: " Kelola user ".into(),
                code: " Identity.User.Manage ".into(),
                description: None,
            })
            .await
            .expect("update sukses");

        let tersimpan = repo
            .find_permission_by_id(permission.id)
            .await
            .expect("query sukses")
            .expect("permission harus ada");
        assert_eq!(tersimpan.name, "Kelola user");
        assert_eq!(tersimpan.code, "identity.user.manage");
    }

    #[tokio::test]
    async fn update_permission_menolak_kode_duplikat() {
        let repo = FakeRoleRepository::new();
        let baca = Permission::new("Baca user", "identity.user.read", None).expect("valid");
        repo.seed_permission(baca.clone());
        repo.seed_permission(
            Permission::new("Kelola user", "identity.user.manage", None).expect("valid"),
        );

        let err = UpdatePermissionHandler::new(&repo)
            .handle(UpdatePermissionCommand {
                id: baca.id,
                name: "Baca user".into(),
                code: "identity.user.manage".into(),
                description: None,
            })
            .await
            .expect_err("kode sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_permission_mengembalikan_not_found() {
        let repo = FakeRoleRepository::new();
        repo.seed_role(Role::new("kasir", None).expect("valid"));

        let err = UpdatePermissionHandler::new(&repo)
            .handle(UpdatePermissionCommand {
                id: Uuid::now_v7(),
                name: "Baca user".into(),
                code: "identity.user.read".into(),
                description: None,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
