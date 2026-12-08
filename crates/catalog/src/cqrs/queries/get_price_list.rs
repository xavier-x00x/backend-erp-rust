//! Query untuk mengambil satu daftar harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::price_list::PriceList, ports::price_list_repository::PriceListRepository};

/// Niat membaca satu daftar harga berdasarkan ID.
pub struct GetPriceListQuery {
    pub id: Uuid,
}

/// Penanganan query detail daftar harga.
pub struct GetPriceListHandler<'a> {
    repo: &'a dyn PriceListRepository,
}

impl<'a> GetPriceListHandler<'a> {
    pub fn new(repo: &'a dyn PriceListRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPriceListQuery) -> Result<PriceList, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("daftar harga tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::price_list::PriceList, ports::testing::FakePriceListRepository};

    #[tokio::test]
    async fn get_price_list_mengembalikan_yang_ada() {
        let repo = FakePriceListRepository::new();
        let price_list = PriceList::new("Harga", None, None, None).expect("data valid");
        repo.create(&price_list).await.expect("seed harus sukses");

        let hasil = GetPriceListHandler::new(&repo)
            .handle(GetPriceListQuery { id: price_list.id })
            .await
            .expect("daftar harga harus ditemukan");

        assert_eq!(hasil.name, "Harga");
    }

    #[tokio::test]
    async fn get_price_list_mengembalikan_not_found() {
        let repo = FakePriceListRepository::new();

        let err = GetPriceListHandler::new(&repo)
            .handle(GetPriceListQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
