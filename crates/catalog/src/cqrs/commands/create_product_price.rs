//! Command untuk membuat harga produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_price::ProductPrice, ports::product_price_repository::ProductPriceRepository,
};

/// Niat membuat harga produk baru.
pub struct CreateProductPriceCommand {
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub markup_pct: BigDecimal,
    pub sell_price: BigDecimal,
}

/// Penanganan command.
pub struct CreateProductPriceHandler<'a> {
    repo: &'a dyn ProductPriceRepository,
}

impl<'a> CreateProductPriceHandler<'a> {
    pub fn new(repo: &'a dyn ProductPriceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateProductPriceCommand) -> Result<Uuid, AppError> {
        let price = ProductPrice::new(
            cmd.price_list_id,
            cmd.product_id,
            cmd.uom_id,
            cmd.markup_pct,
            cmd.sell_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&price).await?;

        Ok(price.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductPriceRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn create_product_price_menyimpan_harga() {
        let repo = FakeProductPriceRepository::new();
        let handler = CreateProductPriceHandler::new(&repo);

        let id = handler
            .handle(CreateProductPriceCommand {
                price_list_id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                markup_pct: BigDecimal::from_str("10").expect("desimal valid"),
                sell_price: BigDecimal::from_str("100").expect("desimal valid"),
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        assert!(
            repo.find_by_id(id)
                .await
                .expect("query harus sukses")
                .is_some()
        );
    }

    #[tokio::test]
    async fn create_product_price_menolak_harga_jual_negatif() {
        let repo = FakeProductPriceRepository::new();
        let handler = CreateProductPriceHandler::new(&repo);

        let err = handler
            .handle(CreateProductPriceCommand {
                price_list_id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                markup_pct: BigDecimal::from(0),
                sell_price: BigDecimal::from(-1),
            })
            .await
            .expect_err("harga jual negatif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
