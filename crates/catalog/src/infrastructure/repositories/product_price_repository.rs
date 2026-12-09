//! Implementasi [`ProductPriceRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::product_price::ProductPrice, infrastructure::models::ProductPriceRow,
    ports::product_price_repository::ProductPriceRepository,
};

/// Repository harga produk berbasis pool MySQL bersama.
pub struct SqlxProductPriceRepository {
    pool: MySqlPool,
}

impl SqlxProductPriceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductPriceRepository for SqlxProductPriceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductPrice>, AppError> {
        let row = sqlx::query_as::<_, ProductPriceRow>(
            "SELECT id, price_list_id, product_id, uom_id, markup_pct, sell_price, created_at, updated_at \
             FROM product_prices WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductPrice>, AppError> {
        let price_list_id = price_list_id.map(|id| id.to_string());
        let product_id = product_id.map(|id| id.to_string());
        let uom_id = uom_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, ProductPriceRow>(
            "SELECT id, price_list_id, product_id, uom_id, markup_pct, sell_price, created_at, updated_at \
             FROM product_prices \
             WHERE (? IS NULL OR price_list_id = ?) \
               AND (? IS NULL OR product_id = ?) \
               AND (? IS NULL OR uom_id = ?) \
             ORDER BY created_at ASC, id ASC \
             LIMIT ? OFFSET ?",
        )
        .bind(price_list_id.as_deref())
        .bind(price_list_id.as_deref())
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
        .bind(uom_id.as_deref())
        .bind(uom_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        let price_list_id = price_list_id.map(|id| id.to_string());
        let product_id = product_id.map(|id| id.to_string());
        let uom_id = uom_id.map(|id| id.to_string());

        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM product_prices \
             WHERE (? IS NULL OR price_list_id = ?) \
               AND (? IS NULL OR product_id = ?) \
               AND (? IS NULL OR uom_id = ?)",
        )
        .bind(price_list_id.as_deref())
        .bind(price_list_id.as_deref())
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
        .bind(uom_id.as_deref())
        .bind(uom_id.as_deref())
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, price: &ProductPrice) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO product_prices (id, price_list_id, product_id, uom_id, markup_pct, sell_price, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(price.id.to_string())
        .bind(price.price_list_id.to_string())
        .bind(price.product_id.to_string())
        .bind(price.uom_id.to_string())
        .bind(&price.markup_pct)
        .bind(&price.sell_price)
        .bind(ts_to_sql(price.created_at))
        .bind(ts_to_sql(price.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "price list, produk, atau uom tidak ditemukan")
        })?;

        Ok(())
    }

    async fn update(&self, price: &ProductPrice) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE product_prices SET price_list_id = ?, product_id = ?, uom_id = ?, markup_pct = ?, sell_price = ?, updated_at = ? WHERE id = ?",
        )
        .bind(price.price_list_id.to_string())
        .bind(price.product_id.to_string())
        .bind(price.uom_id.to_string())
        .bind(&price.markup_pct)
        .bind(&price.sell_price)
        .bind(ts_to_sql(price.updated_at))
        .bind(price.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "price list, produk, atau uom tidak ditemukan")
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("harga produk tidak ditemukan"));
        }

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM product_prices WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("harga produk tidak ditemukan"));
        }

        Ok(())
    }
}
