//! Implementasi [`PriceListItemRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::price_list_item::PriceListItem, infrastructure::models::PriceListItemRow,
    ports::price_list_item_repository::PriceListItemRepository,
};

/// Repository item harga berbasis pool MySQL bersama.
pub struct SqlxPriceListItemRepository {
    pool: MySqlPool,
}

impl SqlxPriceListItemRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PriceListItemRepository for SqlxPriceListItemRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceListItem>, AppError> {
        let row = sqlx::query_as::<_, PriceListItemRow>(
            "SELECT id, price_list_id, product_id, price, valid_from, valid_until, created_at \
             FROM price_list_items WHERE id = ?",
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
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PriceListItem>, AppError> {
        let price_list_id = price_list_id.map(|id| id.to_string());
        let product_id = product_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, PriceListItemRow>(
            "SELECT id, price_list_id, product_id, price, valid_from, valid_until, created_at \
             FROM price_list_items \
             WHERE (? IS NULL OR price_list_id = ?) \
               AND (? IS NULL OR product_id = ?) \
             ORDER BY created_at ASC, id ASC \
             LIMIT ? OFFSET ?",
        )
        .bind(price_list_id.as_deref())
        .bind(price_list_id.as_deref())
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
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
    ) -> Result<u64, AppError> {
        let price_list_id = price_list_id.map(|id| id.to_string());
        let product_id = product_id.map(|id| id.to_string());

        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM price_list_items \
             WHERE (? IS NULL OR price_list_id = ?) \
               AND (? IS NULL OR product_id = ?)",
        )
        .bind(price_list_id.as_deref())
        .bind(price_list_id.as_deref())
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, item: &PriceListItem) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO price_list_items (id, price_list_id, product_id, price, valid_from, valid_until, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.price_list_id.to_string())
        .bind(item.product_id.to_string())
        .bind(&item.price)
        .bind(item.valid_from.map(ts_to_sql))
        .bind(item.valid_until.map(ts_to_sql))
        .bind(ts_to_sql(item.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "price list atau produk tidak ditemukan")
        })?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM price_list_items WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("item harga tidak ditemukan"));
        }

        Ok(())
    }
}
