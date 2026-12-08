//! Command untuk memperbarui produk.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product::Product,
    ports::product_repository::ProductRepository,
};

/// Niat memperbarui produk.
#[allow(clippy::too_many_arguments)]
pub struct UpdateProductCommand {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub brand_id: Option<Uuid>,
    pub price: BigDecimal,
    pub cost_price: Option<BigDecimal>,
    pub stock_quantity: i32,
    pub is_tracked: bool,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdateProductHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> UpdateProductHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateProductCommand) -> Result<Product, AppError> {
        let mut product = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("produk tidak ditemukan"))?;

        if product.sku != cmd.sku.trim()
            && let Some(existing) = self.repo.find_by_sku(&cmd.sku).await?
            && existing.id != cmd.id
        {
            return Err(AppError::conflict("SKU produk sudah dipakai"));
        }

        product
            .update(
                cmd.sku,
                cmd.name,
                cmd.description,
                cmd.category_id,
                cmd.brand_id,
                cmd.price,
                cmd.cost_price,
                cmd.stock_quantity,
                cmd.is_tracked,
                cmd.is_active,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&product).await?;

        Ok(product)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn update_product_memperbarui_data() {
        let repo = FakeProductRepository::new();
        let product = Product::new(
            "SKU-001",
            "Produk A",
            None,
            None,
            None,
            BigDecimal::from_str("100").expect("desimal valid"),
            None,
            0,
            true,
        )
        .expect("data valid");
        repo.create(&product).await.expect("seed harus sukses");

        let hasil = UpdateProductHandler::new(&repo)
            .handle(UpdateProductCommand {
                id: product.id,
                sku: "  SKU-002  ".into(),
                name: "  Produk B  ".into(),
                description: Some("deskripsi".into()),
                category_id: None,
                brand_id: None,
                price: BigDecimal::from_str("200").expect("desimal valid"),
                cost_price: Some(BigDecimal::from_str("150").expect("desimal valid")),
                stock_quantity: 5,
                is_tracked: false,
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.sku, "SKU-002");
        assert_eq!(hasil.name, "Produk B");
        assert_eq!(hasil.stock_quantity, 5);
        assert!(!hasil.is_tracked);
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_product_menolak_sku_duplikat() {
        let repo = FakeProductRepository::new();
        let pertama = Product::new(
            "SKU-001",
            "Produk A",
            None,
            None,
            None,
            BigDecimal::from(0),
            None,
            0,
            true,
        )
        .expect("data valid");
        let kedua = Product::new(
            "SKU-002",
            "Produk B",
            None,
            None,
            None,
            BigDecimal::from(0),
            None,
            0,
            true,
        )
        .expect("data valid");
        repo.create(&pertama).await.expect("seed harus sukses");
        repo.create(&kedua).await.expect("seed harus sukses");

        let err = UpdateProductHandler::new(&repo)
            .handle(UpdateProductCommand {
                id: kedua.id,
                sku: "SKU-001".into(),
                name: "Produk B".into(),
                description: None,
                category_id: None,
                brand_id: None,
                price: BigDecimal::from(0),
                cost_price: None,
                stock_quantity: 0,
                is_tracked: true,
                is_active: true,
            })
            .await
            .expect_err("SKU duplikat harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_product_mengembalikan_not_found() {
        let repo = FakeProductRepository::new();

        let err = UpdateProductHandler::new(&repo)
            .handle(UpdateProductCommand {
                id: Uuid::now_v7(),
                sku: "SKU".into(),
                name: "Produk".into(),
                description: None,
                category_id: None,
                brand_id: None,
                price: BigDecimal::from(0),
                cost_price: None,
                stock_quantity: 0,
                is_tracked: true,
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
