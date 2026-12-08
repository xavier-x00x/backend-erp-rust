//! Query daftar role beserta permission-nya.

use shared::error::AppError;

use crate::{domain::role::Role, ports::role_repository::RoleRepository};

/// Niat membaca semua role.
pub struct ListRolesQuery;

/// Hasil query daftar role, sudah berisi kode permission tiap role.
pub struct ListRolesResult {
    pub items: Vec<Role>,
}

/// Penanganan query daftar role.
pub struct ListRolesHandler<'a> {
    repo: &'a dyn RoleRepository,
}

impl<'a> ListRolesHandler<'a> {
    pub fn new(repo: &'a dyn RoleRepository) -> Self {
        Self { repo }
    }

    /// Daftar role sengaja tidak berhalaman: jumlahnya kecil dan dipakai
    /// sebagai pilihan pada form user.
    pub async fn handle(&self, _query: ListRolesQuery) -> Result<ListRolesResult, AppError> {
        Ok(ListRolesResult {
            items: self.repo.list_roles().await?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeRoleRepository;

    #[tokio::test]
    async fn list_roles_mengurutkan_berdasarkan_nama() {
        let repo = FakeRoleRepository::new();
        repo.seed_role(Role::new("kasir", None).expect("valid"));
        repo.seed_role(Role::new("admin", None).expect("valid"));

        let hasil = ListRolesHandler::new(&repo)
            .handle(ListRolesQuery)
            .await
            .expect("query sukses");

        let nama: Vec<&str> = hasil.items.iter().map(|role| role.name.as_str()).collect();
        assert_eq!(nama, vec!["admin", "kasir"]);
    }
}
