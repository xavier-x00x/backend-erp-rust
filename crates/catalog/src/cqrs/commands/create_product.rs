//! Command untuk membuat produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product::Product,
    ports::product_repository::ProductRepository,
};

/// Niat membuat satu produk baru.
#[allow(clippy::too_many_arguments)]
pub struct CreateProductCommand {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub price: BigDecimal,
    pub cost_price: Option<BigDecimal>,
    pub stock_quantity: i32,
    pub is_tracked: bool,
}

/// Penanganan command; menerima trait agar bisa diuji tanpa DB.
pub struct CreateProductHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> CreateProductHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID produk baru.
    pub async fn handle(&self, cmd: CreateProductCommand) -> Result<Uuid, AppError> {
        let product = Product::new(
            cmd.sku,
            cmd.name,
            cmd.description,
            cmd.category_id,
            cmd.brand_id,
            cmd.price,
            cmd.cost_price,
            cmd.stock_quantity,
            cmd.is_tracked,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        if self.repo.find_by_sku(&product.sku).await?.is_some() {
            return Err(AppError::conflict("SKU produk sudah dipakai"));
        }

        self.repo.create(&product).await?;

        Ok(product.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn create_product_menyimpan_produk_baru() {
        let repo = FakeProductRepository::new();
        let handler = CreateProductHandler::new(&repo);

        let id = handler
            .handle(CreateProductCommand {
                sku: "  SKU-001  ".into(),
                name: "  Produk A  ".into(),
                description: Some("deskripsi".into()),
                category_id: None,
                brand_id: None,
                price: BigDecimal::from_str("12500.50").expect("desimal valid"),
                cost_price: Some(BigDecimal::from_str("10000.00").expect("desimal valid")),
                stock_quantity: 5,
                is_tracked: true,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let product = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(product.map(|item| item.sku), Some("SKU-001".into()));
    }

    #[tokio::test]
    async fn create_product_menolak_sku_kosong() {
        let repo = FakeProductRepository::new();
        let handler = CreateProductHandler::new(&repo);

        let err = handler
            .handle(CreateProductCommand {
                sku: "   ".into(),
                name: "Produk".into(),
                description: None,
                category_id: None,
                brand_id: None,
                price: BigDecimal::from(0),
                cost_price: None,
                stock_quantity: 0,
                is_tracked: true,
            })
            .await
            .expect_err("SKU kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_product_menolak_sku_duplikat() {
        let repo = FakeProductRepository::new();
        let handler = CreateProductHandler::new(&repo);

        handler
            .handle(CreateProductCommand {
                sku: "SKU".into(),
                name: "Produk 1".into(),
                description: None,
                category_id: None,
                brand_id: None,
                price: BigDecimal::from(10),
                cost_price: None,
                stock_quantity: 0,
                is_tracked: true,
            })
            .await
            .expect("pembuatan pertama harus sukses");

        let err = handler
            .handle(CreateProductCommand {
                sku: "  sku ".into(),
                name: "Produk 2".into(),
                description: None,
                category_id: None,
                brand_id: None,
                price: BigDecimal::from(12),
                cost_price: None,
                stock_quantity: 0,
                is_tracked: true,
            })
            .await
            .expect_err("SKU sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }
}
