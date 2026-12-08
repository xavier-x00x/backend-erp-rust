//! Query untuk mengambil satu produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::product::Product, ports::product_repository::ProductRepository};

/// Niat membaca satu produk berdasarkan ID.
pub struct GetProductQuery {
    pub id: Uuid,
}

/// Penanganan query detail produk.
pub struct GetProductHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> GetProductHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetProductQuery) -> Result<Product, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("produk tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::product::Product, ports::testing::FakeProductRepository};
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn get_product_mengembalikan_produk_yang_ada() {
        let repo = FakeProductRepository::new();
        let product = Product::new(
            "SKU",
            "Produk",
            None,
            None,
            None,
            BigDecimal::from(10),
            None,
            0,
            true,
        )
        .expect("data valid");
        repo.create(&product).await.expect("seed harus sukses");

        let hasil = GetProductHandler::new(&repo)
            .handle(GetProductQuery { id: product.id })
            .await
            .expect("produk harus ditemukan");

        assert_eq!(hasil.sku, "SKU");
    }

    #[tokio::test]
    async fn get_product_mengembalikan_not_found() {
        let repo = FakeProductRepository::new();

        let err = GetProductHandler::new(&repo)
            .handle(GetProductQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
