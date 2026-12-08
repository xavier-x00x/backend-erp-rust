//! Command untuk menghapus konversi satuan produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::product_uom_conversion_repository::ProductUomConversionRepository;

/// Niat menghapus konversi satuan produk.
pub struct DeleteProductUomConversionCommand {
    pub id: Uuid,
}

/// Penanganan command.
pub struct DeleteProductUomConversionHandler<'a> {
    repo: &'a dyn ProductUomConversionRepository,
}

impl<'a> DeleteProductUomConversionHandler<'a> {
    pub fn new(repo: &'a dyn ProductUomConversionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeleteProductUomConversionCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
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
    async fn delete_conversion_menghapus_konversi() {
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

        DeleteProductUomConversionHandler::new(&repo)
            .handle(DeleteProductUomConversionCommand { id: conversion.id })
            .await
            .expect("hapus harus sukses");

        assert!(
            repo.find_by_id(conversion.id)
                .await
                .expect("query harus sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_conversion_mengembalikan_not_found() {
        let repo = FakeProductUomConversionRepository::new();

        let err = DeleteProductUomConversionHandler::new(&repo)
            .handle(DeleteProductUomConversionCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
