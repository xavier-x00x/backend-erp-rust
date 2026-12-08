//! Query untuk daftar brand berhalaman.

use shared::error::AppError;

use crate::{domain::brand::Brand, ports::brand_repository::BrandRepository};

/// Batas default jumlah baris per halaman (`rules.md` 19.7).
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar brand.
pub struct ListBrandsQuery {
    pub page: u32,
    pub limit: u32,
}

/// Hasil query yang sudah dinormalisasi, siap dipakai membentuk `meta`.
pub struct ListBrandsResult {
    pub items: Vec<Brand>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar brand.
pub struct ListBrandsHandler<'a> {
    repo: &'a dyn BrandRepository,
}

impl<'a> ListBrandsHandler<'a> {
    pub fn new(repo: &'a dyn BrandRepository) -> Self {
        Self { repo }
    }

    /// Normalisasi `page`/`limit` dilakukan di sini supaya semua pemanggil
    /// (HTTP, CLI, test) mendapat batas yang sama.
    pub async fn handle(&self, query: ListBrandsQuery) -> Result<ListBrandsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self.repo.list(limit, offset).await?;
        let total = self.repo.count().await?;

        Ok(ListBrandsResult {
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
    use crate::ports::testing::FakeBrandRepository;

    async fn seed(repo: &FakeBrandRepository, jumlah: usize) {
        for i in 0..jumlah {
            let brand = Brand::new(format!("Brand {i:02}"), None).expect("nama valid");
            repo.create(&brand).await.expect("seed harus sukses");
        }
    }

    #[tokio::test]
    async fn list_brands_menghitung_meta_dari_total_baris() {
        let repo = FakeBrandRepository::new();
        seed(&repo, 25).await;

        let hasil = ListBrandsHandler::new(&repo)
            .handle(ListBrandsQuery { page: 2, limit: 10 })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 10);
        assert_eq!(hasil.total, 25);
        assert_eq!(hasil.page, 2);
    }

    #[tokio::test]
    async fn list_brands_membatasi_limit_dan_page() {
        let repo = FakeBrandRepository::new();
        seed(&repo, 3).await;

        let hasil = ListBrandsHandler::new(&repo)
            .handle(ListBrandsQuery {
                page: 0,
                limit: 500,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
