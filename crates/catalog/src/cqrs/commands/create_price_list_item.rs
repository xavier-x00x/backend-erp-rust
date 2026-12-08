//! Command untuk membuat item harga.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::price_list_item::PriceListItem,
    ports::price_list_item_repository::PriceListItemRepository,
};

/// Niat membuat satu item harga baru.
pub struct CreatePriceListItemCommand {
    pub price_list_id: Uuid,
    pub product_id: Uuid,
    pub price: BigDecimal,
    pub valid_from: Option<jiff::Timestamp>,
    pub valid_until: Option<jiff::Timestamp>,
}

/// Penanganan command.
pub struct CreatePriceListItemHandler<'a> {
    repo: &'a dyn PriceListItemRepository,
}

impl<'a> CreatePriceListItemHandler<'a> {
    pub fn new(repo: &'a dyn PriceListItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreatePriceListItemCommand) -> Result<Uuid, AppError> {
        let item = PriceListItem::new(
            cmd.price_list_id,
            cmd.product_id,
            cmd.price,
            cmd.valid_from,
            cmd.valid_until,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&item).await?;

        Ok(item.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePriceListItemRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn create_price_list_item_menyimpan_item() {
        let repo = FakePriceListItemRepository::new();
        let handler = CreatePriceListItemHandler::new(&repo);

        let id = handler
            .handle(CreatePriceListItemCommand {
                price_list_id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                price: BigDecimal::from_str("10000.50").expect("desimal valid"),
                valid_from: None,
                valid_until: None,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let item = repo.find_by_id(id).await.expect("query harus sukses");
        assert!(item.is_some());
    }

    #[tokio::test]
    async fn create_price_list_item_menolak_harga_negatif() {
        let repo = FakePriceListItemRepository::new();
        let handler = CreatePriceListItemHandler::new(&repo);

        let err = handler
            .handle(CreatePriceListItemCommand {
                price_list_id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                price: BigDecimal::from(-1),
                valid_from: None,
                valid_until: None,
            })
            .await
            .expect_err("harga negatif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
