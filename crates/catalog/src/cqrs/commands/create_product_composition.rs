//! Command untuk membuat komposisi produk (BOM).

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Niat membuat satu komposisi produk baru.
pub struct CreateProductCompositionCommand {
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: BigDecimal,
    pub scrap_percentage: BigDecimal,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
}

/// Penanganan command.
pub struct CreateProductCompositionHandler<'a> {
    repo: &'a dyn ProductCompositionRepository,
}

impl<'a> CreateProductCompositionHandler<'a> {
    pub fn new(repo: &'a dyn ProductCompositionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateProductCompositionCommand) -> Result<Uuid, AppError> {
        let composition = ProductComposition::new(
            cmd.parent_product_id,
            cmd.component_product_id,
            cmd.quantity,
            cmd.scrap_percentage,
            cmd.uom_id,
            cmd.work_center_id,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&composition).await?;

        Ok(composition.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductCompositionRepository;

    #[tokio::test]
    async fn create_product_composition_menyimpan_komposisi() {
        let repo = FakeProductCompositionRepository::new();
        let handler = CreateProductCompositionHandler::new(&repo);

        let parent_product_id = Uuid::now_v7();
        let component_id = Uuid::now_v7();

        let id = handler
            .handle(CreateProductCompositionCommand {
                parent_product_id,
                component_product_id: component_id,
                quantity: BigDecimal::from(2),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let composition = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(
            composition.map(|item| item.quantity),
            Some(BigDecimal::from(2))
        );
    }

    #[tokio::test]
    async fn create_product_composition_menolak_referensi_diri() {
        let repo = FakeProductCompositionRepository::new();
        let handler = CreateProductCompositionHandler::new(&repo);

        let id = Uuid::now_v7();
        let err = handler
            .handle(CreateProductCompositionCommand {
                parent_product_id: id,
                component_product_id: id,
                quantity: BigDecimal::from(1),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect_err("referensi diri harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_product_composition_menolak_kuantitas_non_positif() {
        let repo = FakeProductCompositionRepository::new();
        let handler = CreateProductCompositionHandler::new(&repo);

        let err = handler
            .handle(CreateProductCompositionCommand {
                parent_product_id: Uuid::now_v7(),
                component_product_id: Uuid::now_v7(),
                quantity: BigDecimal::from(0),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect_err("kuantitas 0 harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
