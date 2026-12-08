//! Command untuk membuat role.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::role::Role, ports::role_repository::RoleRepository};

/// Niat membuat satu role baru.
pub struct CreateRoleCommand {
    pub name: String,
    pub description: Option<String>,
}

/// Penanganan command buat role.
pub struct CreateRoleHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> CreateRoleHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID role baru. Nama duplikat dijawab `409` oleh repository
    /// lewat unique index `uq_roles_name`.
    pub async fn handle(&self, cmd: CreateRoleCommand) -> Result<Uuid, AppError> {
        let role = Role::new(cmd.name, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create_role(&role).await?;

        Ok(role.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeRoleRepository;

    #[tokio::test]
    async fn create_role_menyimpan_role_baru() {
        let repo = FakeRoleRepository::new();

        let id = CreateRoleHandler::new(&repo)
            .handle(CreateRoleCommand {
                name: "  kasir ".into(),
                description: Some("operator POS".into()),
            })
            .await
            .expect("pembuatan sukses");

        let role = repo
            .find_role_by_id(id)
            .await
            .expect("query sukses")
            .expect("role harus ada");
        assert_eq!(role.name, "kasir");
        assert!(role.permissions.is_empty());
    }

    #[tokio::test]
    async fn create_role_menolak_nama_kosong() {
        let repo = FakeRoleRepository::new();

        let err = CreateRoleHandler::new(&repo)
            .handle(CreateRoleCommand {
                name: "  ".into(),
                description: None,
            })
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn create_role_menolak_nama_duplikat() {
        let repo = FakeRoleRepository::new();
        let handler = CreateRoleHandler::new(&repo);

        handler
            .handle(CreateRoleCommand {
                name: "kasir".into(),
                description: None,
            })
            .await
            .expect("pembuatan pertama sukses");

        let err = handler
            .handle(CreateRoleCommand {
                name: "kasir".into(),
                description: None,
            })
            .await
            .expect_err("nama sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }
}
