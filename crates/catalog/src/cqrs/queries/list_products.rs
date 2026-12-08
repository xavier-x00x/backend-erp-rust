//! Query untuk daftar produk berhalaman dengan filter.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product::Product,
    ports::product_repository::{ProductFilter, ProductRepository},
};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar produk.
pub struct ListProductsQuery {
    pub page: u32,
    pub limit: u32,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListProductsResult {
    pub items: Vec<Product>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar produk.
pub struct ListProductsHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> ListProductsHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListProductsQuery) -> Result<ListProductsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let filter = ProductFilter {
            category_id: query.category_id,
            brand_id: query.brand_id,
            is_active: query.is_active,
            search: query.search,
        };

        let items = self.repo.list(&filter, limit, offset).await?;
        let total = self.repo.count(&filter).await?;

        Ok(ListProductsResult {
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
    use crate::ports::testing::FakeProductRepository;

    async fn seed(repo: &FakeProductRepository) {
        for i in 0..3 {
            let product = Product::new(
                format!("SKU{i}"),
                format!("Produk {i}"),
                None,
                None,
                None,
                bigdecimal::BigDecimal::from(i as i64),
                None,
                0,
                true,
            )
            .expect("data valid");
            repo.create(&product).await.expect("seed harus sukses");
        }
        let nonaktif = Product::new(
            "SKU-X",
            "Produk X",
            None,
            None,
            None,
            bigdecimal::BigDecimal::from(1),
            None,
            0,
            true,
        )
        .expect("data valid");
        // tandai nonaktif langsung via repository
        repo.create(&nonaktif).await.expect("seed harus sukses");
        repo.set_active(nonaktif.id, false)
            .await
            .expect("update harus sukses");
    }

    #[tokio::test]
    async fn list_products_menghitung_meta_dari_total_baris() {
        let repo = FakeProductRepository::new();
        seed(&repo).await;

        let hasil = ListProductsHandler::new(&repo)
            .handle(ListProductsQuery {
                page: 1,
                limit: 10,
                category_id: None,
                brand_id: None,
                is_active: None,
                search: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 4);
        assert_eq!(hasil.total, 4);
    }

    #[tokio::test]
    async fn list_products_filter_is_active() {
        let repo = FakeProductRepository::new();
        seed(&repo).await;

        let hasil = ListProductsHandler::new(&repo)
            .handle(ListProductsQuery {
                page: 1,
                limit: 10,
                category_id: None,
                brand_id: None,
                is_active: Some(false),
                search: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 1);
        assert_eq!(hasil.total, 1);
    }

    #[tokio::test]
    async fn list_products_pencarian_prefix() {
        let repo = FakeProductRepository::new();
        seed(&repo).await;

        let hasil = ListProductsHandler::new(&repo)
            .handle(ListProductsQuery {
                page: 1,
                limit: 10,
                category_id: None,
                brand_id: None,
                is_active: None,
                search: Some("SKU1".into()),
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 1);
    }
}
