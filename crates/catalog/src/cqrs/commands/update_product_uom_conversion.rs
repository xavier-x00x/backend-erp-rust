//! Command untuk memperbarui konversi satuan produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_uom_conversion::ProductUomConversion,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
};

/// Niat memperbarui konversi satuan produk.
#[allow(clippy::too_many_arguments)]
pub struct UpdateProductUomConversionCommand {
    pub id: Uuid,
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
pub struct UpdateProductUomConversionHandler<'a> {
    repo: &'a dyn ProductUomConversionRepository,
}

impl<'a> UpdateProductUomConversionHandler<'a> {
    pub fn new(repo: &'a dyn ProductUomConversionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateProductUomConversionCommand,
    ) -> Result<ProductUomConversion, AppError> {
        let mut conversion = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("konversi satuan produk tidak ditemukan"))?;

        conversion
            .update(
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

        self.repo.update(&conversion).await?;

        Ok(conversion)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductUomConversionRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn update_product_uom_conversion_memperbarui_data() {
        let repo = FakeProductUomConversionRepository::new();
        let conversion = ProductUomConversion::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from_str("2.5").expect("desimal valid"),
            Some("BC".into()),
            BigDecimal::from(10),
            BigDecimal::from(5),
            BigDecimal::from(2),
            BigDecimal::from_str("1.25").expect("desimal valid"),
            true,
            3,
        )
        .expect("data valid");
        repo.create(&conversion).await.expect("seed harus sukses");

        let hasil = UpdateProductUomConversionHandler::new(&repo)
            .handle(UpdateProductUomConversionCommand {
                id: conversion.id,
                product_id: conversion.product_id,
                uom_id: conversion.uom_id,
                conversion_rate: BigDecimal::from_str("3.0").expect("desimal valid"),
                barcode: Some("BC-2".into()),
                length: BigDecimal::from(1),
                width: BigDecimal::from(2),
                height: BigDecimal::from(3),
                weight: BigDecimal::from_str("0.5").expect("desimal valid"),
                is_stackable: false,
                max_stack_layer: 1,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.barcode.as_deref(), Some("BC-2"));
        assert!(!hasil.is_stackable);
        assert_eq!(hasil.max_stack_layer, 1);
    }

    #[tokio::test]
    async fn update_product_uom_conversion_menolak_rate_non_positif() {
        let repo = FakeProductUomConversionRepository::new();
        let conversion = ProductUomConversion::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(1),
            None,
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
            false,
            0,
        )
        .expect("data valid");
        repo.create(&conversion).await.expect("seed harus sukses");

        let err = UpdateProductUomConversionHandler::new(&repo)
            .handle(UpdateProductUomConversionCommand {
                id: conversion.id,
                product_id: conversion.product_id,
                uom_id: conversion.uom_id,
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
    }

    #[tokio::test]
    async fn update_product_uom_conversion_mengembalikan_not_found() {
        let repo = FakeProductUomConversionRepository::new();

        let err = UpdateProductUomConversionHandler::new(&repo)
            .handle(UpdateProductUomConversionCommand {
                id: Uuid::now_v7(),
                product_id: Uuid::now_v7(),
                uom_id: Uuid::now_v7(),
                conversion_rate: BigDecimal::from(1),
                barcode: None,
                length: BigDecimal::from(0),
                width: BigDecimal::from(0),
                height: BigDecimal::from(0),
                weight: BigDecimal::from(0),
                is_stackable: false,
                max_stack_layer: 0,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
