//! Query untuk daftar item harga berhalaman.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::price_list_item::PriceListItem,
    ports::price_list_item_repository::PriceListItemRepository,
};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar item harga.
pub struct ListPriceListItemsQuery {
    pub page: u32,
    pub limit: u32,
    pub price_list_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListPriceListItemsResult {
    pub items: Vec<PriceListItem>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar item harga.
pub struct ListPriceListItemsHandler<'a> {
    repo: &'a dyn PriceListItemRepository,
}

impl<'a> ListPriceListItemsHandler<'a> {
    pub fn new(repo: &'a dyn PriceListItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPriceListItemsQuery,
    ) -> Result<ListPriceListItemsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self
            .repo
            .list(query.price_list_id, query.product_id, limit, offset)
            .await?;
        let total = self
            .repo
            .count(query.price_list_id, query.product_id)
            .await?;

        Ok(ListPriceListItemsResult {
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
    use crate::ports::testing::FakePriceListItemRepository;

    #[tokio::test]
    async fn list_price_list_items_menghitung_meta() {
        let repo = FakePriceListItemRepository::new();
        for _ in 0..3 {
            let item = PriceListItem::new(
                Uuid::now_v7(),
                Uuid::now_v7(),
                bigdecimal::BigDecimal::from(10),
                None,
                None,
            )
            .expect("data valid");
            repo.create(&item).await.expect("seed harus sukses");
        }

        let hasil = ListPriceListItemsHandler::new(&repo)
            .handle(ListPriceListItemsQuery {
                page: 1,
                limit: 10,
                price_list_id: None,
                product_id: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 3);
        assert_eq!(hasil.total, 3);
    }
}
