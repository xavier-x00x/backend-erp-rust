//! Command untuk memperbarui harga produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_price::ProductPrice, ports::product_price_repository::ProductPriceRepository,
};

/// Niat memperbarui harga produk.
pub struct UpdateProductPriceCommand {
    pub id: Uuid,
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub markup_pct: BigDecimal,
    pub sell_price: BigDecimal,
}

/// Penanganan command.
pub struct UpdateProductPriceHandler<'a> {
    repo: &'a dyn ProductPriceRepository,
}

impl<'a> UpdateProductPriceHandler<'a> {
    pub fn new(repo: &'a dyn ProductPriceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateProductPriceCommand) -> Result<ProductPrice, AppError> {
        let mut price = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("harga produk tidak ditemukan"))?;

        price
            .update(
                cmd.price_list_id,
                cmd.product_id,
                cmd.uom_id,
                cmd.markup_pct,
                cmd.sell_price,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&price).await?;

        Ok(price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductPriceRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn update_product_price_memperbarui_data() {
        let repo = FakeProductPriceRepository::new();
        let price = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            BigDecimal::from(100),
        )
        .expect("data valid");
        repo.create(&price).await.expect("seed harus sukses");

        let hasil = UpdateProductPriceHandler::new(&repo)
            .handle(UpdateProductPriceCommand {
                id: price.id,
                price_list_id: price.price_list_id,
                product_id: price.product_id,
                uom_id: price.uom_id,
                markup_pct: BigDecimal::from_str("10").expect("desimal valid"),
                sell_price: BigDecimal::from_str("200").expect("desimal valid"),
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.markup_pct, BigDecimal::from(10));
        assert_eq!(hasil.sell_price, BigDecimal::from(200));
    }

    #[tokio::test]
    async fn update_product_price_menolak_harga_jual_negatif() {
        let repo = FakeProductPriceRepository::new();
        let price = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            BigDecimal::from(100),
        )
        .expect("data valid");
        repo.create(&price).await.expect("seed harus sukses");

        let err = UpdateProductPriceHandler::new(&repo)
            .handle(UpdateProductPriceCommand {
                id: price.id,
                price_list_id: price.price_list_id,
                product_id: price.product_id,
                uom_id: price.uom_id,
                markup_pct: BigDecimal::from(0),
                sell_price: BigDecimal::from(-1),
            })
            .await
            .expect_err("harga jual negatif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn update_product_price_mengembalikan_not_found() {
        let repo = FakeProductPriceRepository::new();

        let err = UpdateProductPriceHandler::new(&repo)
            .handle(UpdateProductPriceCommand {
                id: Uuid::now_v7(),
                price_list_id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                markup_pct: BigDecimal::from(0),
                sell_price: BigDecimal::from(0),
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
