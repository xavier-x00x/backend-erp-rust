//! Command untuk membuat permission.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::role::Permission, ports::role_repository::RoleRepository};

/// Niat membuat satu permission baru.
pub struct CreatePermissionCommand {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

/// Penanganan command buat permission.
pub struct CreatePermissionHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> CreatePermissionHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Kode permission dipakai middleware, jadi dinormalisasi domain lebih dulu
    /// (huruf kecil, tanpa spasi) sebelum disimpan.
    pub async fn handle(&self, cmd: CreatePermissionCommand) -> Result<Uuid, AppError> {
        let permission = Permission::new(cmd.name, cmd.code, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create_permission(&permission).await?;

        Ok(permission.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeRoleRepository;

    #[tokio::test]
    async fn create_permission_menormalkan_kode() {
        let repo = FakeRoleRepository::new();

        let id = CreatePermissionHandler::new(&repo)
            .handle(CreatePermissionCommand {
                name: "Kelola user".into(),
                code: " Identity.User.Manage ".into(),
                description: None,
            })
            .await
            .expect("pembuatan sukses");

        let permissions = repo.list_permissions().await.expect("query sukses");
        let permission = permissions
            .iter()
            .find(|permission| permission.id == id)
            .expect("permission harus ada");
        assert_eq!(permission.code, "identity.user.manage");
    }

    #[tokio::test]
    async fn create_permission_menolak_kode_berspasi() {
        let repo = FakeRoleRepository::new();

        let err = CreatePermissionHandler::new(&repo)
            .handle(CreatePermissionCommand {
                name: "Kelola user".into(),
                code: "identity user".into(),
                description: None,
            })
            .await
            .expect_err("kode dengan spasi harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
