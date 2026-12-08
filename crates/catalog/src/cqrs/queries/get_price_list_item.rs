//! Query untuk mengambil satu item harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::price_list_item::PriceListItem,
    ports::price_list_item_repository::PriceListItemRepository,
};

/// Niat membaca satu item harga berdasarkan ID.
pub struct GetPriceListItemQuery {
    pub id: Uuid,
}

/// Penanganan query detail item harga.
pub struct GetPriceListItemHandler<'a> {
    repo: &'a dyn PriceListItemRepository,
}

impl<'a> GetPriceListItemHandler<'a> {
    pub fn new(repo: &'a dyn PriceListItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPriceListItemQuery) -> Result<PriceListItem, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("item harga tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::price_list_item::PriceListItem, ports::testing::FakePriceListItemRepository,
    };
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn get_price_list_item_mengembalikan_yang_ada() {
        let repo = FakePriceListItemRepository::new();
        let item = PriceListItem::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(10),
            None,
            None,
        )
        .expect("data valid");
        repo.create(&item).await.expect("seed harus sukses");

        let hasil = GetPriceListItemHandler::new(&repo)
            .handle(GetPriceListItemQuery { id: item.id })
            .await
            .expect("item harus ditemukan");

        assert_eq!(hasil.id, item.id);
    }

    #[tokio::test]
    async fn get_price_list_item_mengembalikan_not_found() {
        let repo = FakePriceListItemRepository::new();

        let err = GetPriceListItemHandler::new(&repo)
            .handle(GetPriceListItemQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
