//! Query untuk daftar kategori berhalaman.

use shared::error::AppError;

use crate::{domain::category::Category, ports::category_repository::CategoryRepository};

/// Batas default jumlah baris per halaman (`rules.md` 19.7).
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar kategori.
pub struct ListCategoriesQuery {
    pub page: u32,
    pub limit: u32,
}

/// Hasil query yang sudah dinormalisasi, siap dipakai membentuk `meta`.
pub struct ListCategoriesResult {
    pub items: Vec<Category>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar kategori.
pub struct ListCategoriesHandler<'a> {
    repo: &'a dyn CategoryRepository,
}

impl<'a> ListCategoriesHandler<'a> {
    pub fn new(repo: &'a dyn CategoryRepository) -> Self {
        Self { repo }
    }

    /// Normalisasi `page`/`limit` dilakukan di sini supaya semua pemanggil
    /// (HTTP, CLI, test) mendapat batas yang sama.
    pub async fn handle(
        &self,
        query: ListCategoriesQuery,
    ) -> Result<ListCategoriesResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self.repo.list(limit, offset).await?;
        let total = self.repo.count().await?;

        Ok(ListCategoriesResult {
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
    use crate::ports::testing::FakeCategoryRepository;

    async fn seed(repo: &FakeCategoryRepository, jumlah: usize) {
        for i in 0..jumlah {
            let kategori = Category::new(format!("Kategori {i:02}"), None, None, i as i32)
                .expect("nama valid");
            repo.create(&kategori).await.expect("seed harus sukses");
        }
    }

    #[tokio::test]
    async fn list_categories_menghitung_meta_dari_total_baris() {
        let repo = FakeCategoryRepository::new();
        seed(&repo, 25).await;

        let hasil = ListCategoriesHandler::new(&repo)
            .handle(ListCategoriesQuery { page: 2, limit: 10 })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 10);
        assert_eq!(hasil.total, 25);
        assert_eq!(hasil.page, 2);
    }

    #[tokio::test]
    async fn list_categories_membatasi_limit_dan_page() {
        let repo = FakeCategoryRepository::new();
        seed(&repo, 3).await;

        let hasil = ListCategoriesHandler::new(&repo)
            .handle(ListCategoriesQuery {
                page: 0,
                limit: 500,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
