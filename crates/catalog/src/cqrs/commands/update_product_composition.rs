//! Command untuk memperbarui komposisi produk (BOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Niat memperbarui komposisi produk.
pub struct UpdateProductCompositionCommand {
    pub id: Uuid,
    pub product_id: Uuid,
    pub component_product_id: Uuid,
    pub quantity: i32,
    pub uom_id: Option<Uuid>,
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
                cmd.product_id,
                cmd.component_product_id,
                cmd.quantity,
                cmd.uom_id,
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
        let composition =
            ProductComposition::new(Uuid::now_v7(), Uuid::now_v7(), 2, None).expect("data valid");
        repo.create(&composition).await.expect("seed harus sukses");

        let hasil = UpdateProductCompositionHandler::new(&repo)
            .handle(UpdateProductCompositionCommand {
                id: composition.id,
                product_id: composition.product_id,
                component_product_id: composition.component_product_id,
                quantity: 5,
                uom_id: None,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.quantity, 5);
    }

    #[tokio::test]
    async fn update_product_composition_menolak_referensi_diri() {
        let repo = FakeProductCompositionRepository::new();
        let product_id = Uuid::now_v7();
        let composition =
            ProductComposition::new(product_id, Uuid::now_v7(), 2, None).expect("data valid");
        repo.create(&composition).await.expect("seed harus sukses");

        let err = UpdateProductCompositionHandler::new(&repo)
            .handle(UpdateProductCompositionCommand {
                id: composition.id,
                product_id,
                component_product_id: product_id,
                quantity: 2,
                uom_id: None,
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
                product_id: Uuid::now_v7(),
                component_product_id: Uuid::now_v7(),
                quantity: 1,
                uom_id: None,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
