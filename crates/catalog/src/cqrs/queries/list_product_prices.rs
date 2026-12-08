//! Query untuk daftar harga produk berhalaman.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_price::ProductPrice, ports::product_price_repository::ProductPriceRepository,
};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar harga produk.
pub struct ListProductPricesQuery {
    pub page: u32,
    pub limit: u32,
    pub price_list_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub uom_id: Option<Uuid>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListProductPricesResult {
    pub items: Vec<ProductPrice>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar harga produk.
pub struct ListProductPricesHandler<'a> {
    repo: &'a dyn ProductPriceRepository,
}

impl<'a> ListProductPricesHandler<'a> {
    pub fn new(repo: &'a dyn ProductPriceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListProductPricesQuery,
    ) -> Result<ListProductPricesResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self
            .repo
            .list(
                query.price_list_id,
                query.product_id,
                query.uom_id,
                limit,
                offset,
            )
            .await?;
        let total = self
            .repo
            .count(query.price_list_id, query.product_id, query.uom_id)
            .await?;

        Ok(ListProductPricesResult {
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
    use crate::ports::testing::FakeProductPriceRepository;
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn list_product_prices_menghitung_meta() {
        let repo = FakeProductPriceRepository::new();
        for _ in 0..3 {
            let price = ProductPrice::new(
                Uuid::now_v7(),
                Uuid::now_v7(),
                Uuid::now_v7(),
                BigDecimal::from(0),
                BigDecimal::from(10),
            )
            .expect("data valid");
            repo.create(&price).await.expect("seed harus sukses");
        }

        let hasil = ListProductPricesHandler::new(&repo)
            .handle(ListProductPricesQuery {
                page: 1,
                limit: 10,
                price_list_id: None,
                product_id: None,
                uom_id: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 3);
        assert_eq!(hasil.total, 3);
    }
}
