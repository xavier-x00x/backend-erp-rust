//! Query untuk mengambil satu komposisi produk (BOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Niat membaca satu komposisi produk berdasarkan ID.
pub struct GetProductCompositionQuery {
    pub id: Uuid,
}

/// Penanganan query detail komposisi produk.
pub struct GetProductCompositionHandler<'a> {
    repo: &'a dyn ProductCompositionRepository,
}

impl<'a> GetProductCompositionHandler<'a> {
    pub fn new(repo: &'a dyn ProductCompositionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetProductCompositionQuery,
    ) -> Result<ProductComposition, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("komposisi produk tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::product_composition::ProductComposition,
        ports::testing::FakeProductCompositionRepository,
    };

    #[tokio::test]
    async fn get_product_composition_mengembalikan_yang_ada() {
        let repo = FakeProductCompositionRepository::new();
        let composition = ProductComposition::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            bigdecimal::BigDecimal::from(2),
            bigdecimal::BigDecimal::from(0),
            Uuid::now_v7(),
            None,
        )
        .expect("data valid");
        repo.create(&composition).await.expect("seed harus sukses");

        let hasil = GetProductCompositionHandler::new(&repo)
            .handle(GetProductCompositionQuery { id: composition.id })
            .await
            .expect("komposisi harus ditemukan");

        assert_eq!(hasil.id, composition.id);
    }

    #[tokio::test]
    async fn get_product_composition_mengembalikan_not_found() {
        let repo = FakeProductCompositionRepository::new();

        let err = GetProductCompositionHandler::new(&repo)
            .handle(GetProductCompositionQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
