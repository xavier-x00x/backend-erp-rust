//! Query untuk daftar daftar harga berhalaman.

use shared::error::AppError;

use crate::{domain::price_list::PriceList, ports::price_list_repository::PriceListRepository};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar daftar harga.
pub struct ListPriceListsQuery {
    pub page: u32,
    pub limit: u32,
    pub is_active: Option<bool>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListPriceListsResult {
    pub items: Vec<PriceList>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar daftar harga.
pub struct ListPriceListsHandler<'a> {
    repo: &'a dyn PriceListRepository,
}

impl<'a> ListPriceListsHandler<'a> {
    pub fn new(repo: &'a dyn PriceListRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPriceListsQuery,
    ) -> Result<ListPriceListsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self.repo.list(query.is_active, limit, offset).await?;
        let total = self.repo.count(query.is_active).await?;

        Ok(ListPriceListsResult {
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
    use crate::ports::testing::FakePriceListRepository;

    #[tokio::test]
    async fn list_price_lists_menghitung_meta() {
        let repo = FakePriceListRepository::new();
        for i in 0..3 {
            let price_list =
                PriceList::new(format!("Harga {i}"), None, None, None).expect("data valid");
            repo.create(&price_list).await.expect("seed harus sukses");
        }

        let hasil = ListPriceListsHandler::new(&repo)
            .handle(ListPriceListsQuery {
                page: 1,
                limit: 10,
                is_active: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 3);
        assert_eq!(hasil.total, 3);
    }
}
