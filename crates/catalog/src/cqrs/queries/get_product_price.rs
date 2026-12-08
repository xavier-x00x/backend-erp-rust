//! Query untuk mengambil satu harga produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_price::ProductPrice,
    ports::product_price_repository::ProductPriceRepository,
};

/// Niat membaca satu harga produk berdasarkan ID.
pub struct GetProductPriceQuery {
    pub id: Uuid,
}

/// Penanganan query detail harga produk.
pub struct GetProductPriceHandler<'a> {
    repo: &'a dyn ProductPriceRepository,
}

impl<'a> GetProductPriceHandler<'a> {
    pub fn new(repo: &'a dyn ProductPriceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetProductPriceQuery) -> Result<ProductPrice, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("harga produk tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::product_price::ProductPrice,
        ports::testing::FakeProductPriceRepository,
    };
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn get_product_price_mengembalikan_yang_ada() {
        let repo = FakeProductPriceRepository::new();
        let price = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            BigDecimal::from(10),
        )
        .expect("data valid");
        repo.create(&price).await.expect("seed harus sukses");

        let hasil = GetProductPriceHandler::new(&repo)
            .handle(GetProductPriceQuery { id: price.id })
            .await
            .expect("harga harus ditemukan");

        assert_eq!(hasil.id, price.id);
    }

    #[tokio::test]
    async fn get_product_price_mengembalikan_not_found() {
        let repo = FakeProductPriceRepository::new();

        let err = GetProductPriceHandler::new(&repo)
            .handle(GetProductPriceQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
