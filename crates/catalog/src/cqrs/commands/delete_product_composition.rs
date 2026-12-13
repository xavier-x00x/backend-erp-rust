//! Command untuk menghapus komposisi produk (BOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::product_composition_repository::ProductCompositionRepository;

/// Niat menghapus komposisi produk.
pub struct DeleteProductCompositionCommand {
    pub id: Uuid,
}

/// Penanganan command.
pub struct DeleteProductCompositionHandler<'a> {
    repo: &'a dyn ProductCompositionRepository,
}

impl<'a> DeleteProductCompositionHandler<'a> {
    pub fn new(repo: &'a dyn ProductCompositionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeleteProductCompositionCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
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
    async fn delete_product_composition_menghapus_komposisi() {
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

        DeleteProductCompositionHandler::new(&repo)
            .handle(DeleteProductCompositionCommand { id: composition.id })
            .await
            .expect("hapus harus sukses");

        assert!(
            repo.find_by_id(composition.id)
                .await
                .expect("query harus sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_product_composition_mengembalikan_not_found() {
        let repo = FakeProductCompositionRepository::new();

        let err = DeleteProductCompositionHandler::new(&repo)
            .handle(DeleteProductCompositionCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
