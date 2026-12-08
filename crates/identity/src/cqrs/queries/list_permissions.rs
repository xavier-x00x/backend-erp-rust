//! Query daftar permission.

use shared::error::AppError;

use crate::{domain::role::Permission, ports::role_repository::RoleRepository};

/// Niat membaca semua permission.
pub struct ListPermissionsQuery;

/// Hasil query daftar permission.
pub struct ListPermissionsResult {
    pub items: Vec<Permission>,
}

/// Penanganan query daftar permission.
pub struct ListPermissionsHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> ListPermissionsHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Daftar tidak berhalaman karena permission adalah katalog tetap yang
    /// ditentukan kode, bukan data masukan bebas.
    pub async fn handle(
        &self,
        _query: ListPermissionsQuery,
    ) -> Result<ListPermissionsResult, AppError> {
        Ok(ListPermissionsResult {
            items: self.repo.list_permissions().await?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::role::Permission, ports::testing::FakeRoleRepository};

    #[tokio::test]
    async fn list_permissions_mengurutkan_berdasarkan_kode() {
        let repo = FakeRoleRepository::new();
        repo.seed_permission(Permission::new("B", "b.code", None).expect("valid"));
        repo.seed_permission(Permission::new("A", "a.code", None).expect("valid"));

        let hasil = ListPermissionsHandler::new(&repo)
            .handle(ListPermissionsQuery)
            .await
            .expect("query sukses");

        let kode: Vec<&str> = hasil.items.iter().map(|item| item.code.as_str()).collect();
        assert_eq!(kode, vec!["a.code", "b.code"]);
    }
}
