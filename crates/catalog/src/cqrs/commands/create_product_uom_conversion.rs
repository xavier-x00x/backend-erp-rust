//! Command untuk membuat konversi satuan produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_uom_conversion::ProductUomConversion,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
};

/// Niat membuat konversi satuan produk baru.
#[allow(clippy::too_many_arguments)]
pub struct CreateProductUomConversionCommand {
    pub product_id: Uuid,
    pub uom_id: Uuid,
    pub conversion_rate: BigDecimal,
    pub barcode: Option<String>,
    pub length: BigDecimal,
    pub width: BigDecimal,
    pub height: BigDecimal,
    pub weight: BigDecimal,
    pub is_stackable: bool,
    pub max_stack_layer: i32,
}

/// Penanganan command.
pub struct CreateProductUomConversionHandler<'a> {
    repo: &'a dyn ProductUomConversionRepository,
}

impl<'a> CreateProductUomConversionHandler<'a> {
    pub fn new(repo: &'a dyn ProductUomConversionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreateProductUomConversionCommand) -> Result<Uuid, AppError> {
        let conversion = ProductUomConversion::new(
            cmd.product_id,
            cmd.uom_id,
            cmd.conversion_rate,
            cmd.barcode,
            cmd.length,
            cmd.width,
            cmd.height,
            cmd.weight,
            cmd.is_stackable,
            cmd.max_stack_layer,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&conversion).await?;

        Ok(conversion.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductUomConversionRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn create_conversion_menyimpan_konversi() {
        let repo = FakeProductUomConversionRepository::new();
        let handler = CreateProductUomConversionHandler::new(&repo);

        let id = handler
            .handle(CreateProductUomConversionCommand {
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                conversion_rate: BigDecimal::from_str("2.5").expect("desimal valid"),
                barcode: Some("  BC  ".into()),
                length: BigDecimal::from(10),
                width: BigDecimal::from(5),
                height: BigDecimal::from(2),
                weight: BigDecimal::from_str("1.25").expect("desimal valid"),
                is_stackable: true,
                max_stack_layer: 3,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        assert!(
            repo.find_by_id(id)
                .await
                .expect("query harus sukses")
                .is_some()
        );
    }

    #[tokio::test]
    async fn create_conversion_menolak_rate_non_positif() {
        let repo = FakeProductUomConversionRepository::new();
        let handler = CreateProductUomConversionHandler::new(&repo);

        let err = handler
            .handle(CreateProductUomConversionCommand {
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                conversion_rate: BigDecimal::from(0),
                barcode: None,
                length: BigDecimal::from(0),
                width: BigDecimal::from(0),
                height: BigDecimal::from(0),
                weight: BigDecimal::from(0),
                is_stackable: false,
                max_stack_layer: 0,
            })
            .await
            .expect_err("rate 0 harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
