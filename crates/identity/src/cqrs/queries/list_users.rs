//! Query daftar user dengan filter dan paginasi.

use shared::error::AppError;

use crate::{
    domain::user::User,
    ports::user_repository::{UserFilter, UserRepository},
};

/// Batas default jumlah baris per halaman (`rules.md` 19.7).
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar user.
pub struct ListUsersQuery {
    pub page: u32,
    pub limit: u32,
    pub is_active: Option<bool>,
    pub role: Option<String>,
}

/// Hasil query yang sudah dinormalisasi, siap dipakai membentuk `meta`.
pub struct ListUsersResult {
    pub items: Vec<User>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar user.
pub struct ListUsersHandler<'a> {
    repo: &'a dyn UserRepository,
}

impl<'a> ListUsersHandler<'a> {
    pub fn new(repo: &'a dyn UserRepository) -> Self {
        Self { repo }
    }

    /// Normalisasi `page`/`limit` di satu tempat agar semua pemanggil sama.
    pub async fn handle(&self, query: ListUsersQuery) -> Result<ListUsersResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let filter = UserFilter {
            is_active: query.is_active,
            role: query.role.map(|role| role.trim().to_lowercase()),
        };

        let items = self.repo.list(&filter, limit, offset).await?;
        let total = self.repo.count(&filter).await?;

        Ok(ListUsersResult {
            items,
            page,
            limit,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::user::User, ports::testing::FakeUserRepository};

    fn query() -> ListUsersQuery {
        ListUsersQuery {
            page: 1,
            limit: DEFAULT_LIMIT,
            is_active: None,
            role: None,
        }
    }

    #[tokio::test]
    async fn list_users_memfilter_role_dan_status() {
        let repo = FakeUserRepository::new();
        repo.seed(
            User::new("admin@contoh.com", "hash", None, Some("admin".into())).expect("valid"),
        );
        repo.seed(
            User::new("kasir@contoh.com", "hash", None, Some("kasir".into())).expect("valid"),
        );
        let nonaktif =
            User::new("lama@contoh.com", "hash", None, Some("kasir".into())).expect("valid");
        repo.seed(nonaktif.clone());
        repo.set_active(nonaktif.id, false)
            .await
            .expect("nonaktifkan sukses");

        let hasil = ListUsersHandler::new(&repo)
            .handle(ListUsersQuery {
                role: Some(" KASIR ".into()),
                is_active: Some(true),
                ..query()
            })
            .await
            .expect("query sukses");

        assert_eq!(hasil.total, 1);
        assert_eq!(hasil.items.len(), 1);
        assert_eq!(hasil.items[0].email, "kasir@contoh.com");
    }

    #[tokio::test]
    async fn list_users_membatasi_limit_dan_page() {
        let repo = FakeUserRepository::new();
        repo.seed(User::new("a@contoh.com", "hash", None, None).expect("valid"));

        let hasil = ListUsersHandler::new(&repo)
            .handle(ListUsersQuery {
                page: 0,
                limit: 500,
                is_active: None,
                role: None,
            })
            .await
            .expect("query sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
