//! Command untuk memperbarui komposisi produk (BOM).

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Niat memperbarui komposisi produk.
pub struct UpdateProductCompositionCommand {
    pub id: Uuid,
    pub parent_product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: BigDecimal,
    pub scrap_percentage: BigDecimal,
    pub uom_id: Uuid,
    pub work_center_id: Option<Uuid>,
}

/// Penanganan command.
pub struct UpdateProductCompositionHandler<'a> {
    repo: &'a dyn ProductCompositionRepository,
}

impl<'a> UpdateProductCompositionHandler<'a> {
    pub fn new(repo: &'a dyn ProductCompositionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateProductCompositionCommand,
    ) -> Result<ProductComposition, AppError> {
        let mut composition = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("komposisi produk tidak ditemukan"))?;

        composition
            .update(
                cmd.parent_product_id,
                cmd.component_product_id,
                cmd.quantity,
                cmd.scrap_percentage,
                cmd.uom_id,
                cmd.work_center_id,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&composition).await?;

        Ok(composition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductCompositionRepository;

    #[tokio::test]
    async fn update_product_composition_memperbarui_data() {
        let repo = FakeProductCompositionRepository::new();
        let composition = ProductComposition::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(2),
            BigDecimal::from(0),
            Uuid::now_v7(),
            None,
        )
        .expect("data valid");
        repo.create(&composition).await.expect("seed harus sukses");

        let hasil = UpdateProductCompositionHandler::new(&repo)
            .handle(UpdateProductCompositionCommand {
                id: composition.id,
                parent_product_id: composition.parent_product_id,
                component_product_id: composition.component_product_id,
                quantity: BigDecimal::from(5),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.quantity, BigDecimal::from(5));
    }

    #[tokio::test]
    async fn update_product_composition_menolak_referensi_diri() {
        let repo = FakeProductCompositionRepository::new();
        let parent_product_id = Uuid::now_v7();
        let composition = ProductComposition::new(
            parent_product_id,
            Uuid::now_v7(),
            BigDecimal::from(2),
            BigDecimal::from(0),
            Uuid::now_v7(),
            None,
        )
        .expect("data valid");
        repo.create(&composition).await.expect("seed harus sukses");

        let err = UpdateProductCompositionHandler::new(&repo)
            .handle(UpdateProductCompositionCommand {
                id: composition.id,
                parent_product_id,
                component_product_id: parent_product_id,
                quantity: BigDecimal::from(2),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect_err("referensi diri harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn update_product_composition_mengembalikan_not_found() {
        let repo = FakeProductCompositionRepository::new();

        let err = UpdateProductCompositionHandler::new(&repo)
            .handle(UpdateProductCompositionCommand {
                id: Uuid::now_v7(),
                parent_product_id: Uuid::now_v7(),
                component_product_id: Uuid::now_v7(),
                quantity: BigDecimal::from(1),
                scrap_percentage: BigDecimal::from(0),
                uom_id: Uuid::now_v7(),
                work_center_id: None,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
