//! Query untuk mengambil satu konversi satuan produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_uom_conversion::ProductUomConversion,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
};

/// Niat membaca satu konversi satuan produk berdasarkan ID.
pub struct GetProductUomConversionQuery {
    pub id: Uuid,
}

/// Penanganan query detail konversi satuan produk.
pub struct GetProductUomConversionHandler<'a> {
    repo: &'a dyn ProductUomConversionRepository,
}

impl<'a> GetProductUomConversionHandler<'a> {
    pub fn new(repo: &'a dyn ProductUomConversionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetProductUomConversionQuery,
    ) -> Result<ProductUomConversion, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("konversi satuan produk tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::product_uom_conversion::ProductUomConversion,
        ports::testing::FakeProductUomConversionRepository,
    };
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn get_conversion_mengembalikan_yang_ada() {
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

        let hasil = GetProductUomConversionHandler::new(&repo)
            .handle(GetProductUomConversionQuery { id: conversion.id })
            .await
            .expect("konversi harus ditemukan");

        assert_eq!(hasil.id, conversion.id);
    }

    #[tokio::test]
    async fn get_conversion_mengembalikan_not_found() {
        let repo = FakeProductUomConversionRepository::new();

        let err = GetProductUomConversionHandler::new(&repo)
            .handle(GetProductUomConversionQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
