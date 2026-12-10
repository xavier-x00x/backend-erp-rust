use crate::ports::product_catalog_reader::ProductCatalogReader;
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Membaca harga produk tanpa menulis tabel catalog.
#[derive(Debug, Default)]
pub struct SqlxProductCatalogReader;

impl SqlxProductCatalogReader {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl ProductCatalogReader for SqlxProductCatalogReader {
    async fn find_price(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
    ) -> Result<Option<BigDecimal>, AppError> {
        let price = sqlx::query_scalar::<_, BigDecimal>(
            "SELECT price FROM products WHERE id = ? AND is_active = TRUE",
        )
        .bind(product_id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        Ok(price)
    }
}
