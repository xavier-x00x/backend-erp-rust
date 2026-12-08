//! Query untuk mengambil satu satuan.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::uom::Uom, ports::uom_repository::UomRepository};

/// Niat membaca satu satuan berdasarkan ID.
pub struct GetUomQuery {
    pub id: Uuid,
}

/// Penanganan query detail satuan.
pub struct GetUomHandler<'a> {
    repo: &'a dyn UomRepository,
}

impl<'a> GetUomHandler<'a> {
    pub fn new(repo: &'a dyn UomRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetUomQuery) -> Result<Uom, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("satuan tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::uom::Uom, ports::testing::FakeUomRepository};

    #[tokio::test]
    async fn get_uom_mengembalikan_satuan_yang_ada() {
        let repo = FakeUomRepository::new();
        let uom = Uom::new("PCS", "Pieces", Some("pcs".into())).expect("data valid");
        repo.create(&uom).await.expect("seed harus sukses");

        let hasil = GetUomHandler::new(&repo)
            .handle(GetUomQuery { id: uom.id })
            .await
            .expect("satuan harus ditemukan");

        assert_eq!(hasil.code, "PCS");
    }

    #[tokio::test]
    async fn get_uom_mengembalikan_not_found() {
        let repo = FakeUomRepository::new();

        let err = GetUomHandler::new(&repo)
            .handle(GetUomQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
