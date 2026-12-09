//! Implementasi [`ProductUomConversionRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::product_uom_conversion::ProductUomConversion,
    infrastructure::models::ProductUomConversionRow,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
};

/// Repository konversi satuan produk berbasis pool MySQL bersama.
pub struct SqlxProductUomConversionRepository {
    pool: MySqlPool,
}

impl SqlxProductUomConversionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductUomConversionRepository for SqlxProductUomConversionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductUomConversion>, AppError> {
        let row = sqlx::query_as::<_, ProductUomConversionRow>(
            "SELECT id, product_id, uom_id, conversion_rate, barcode, length, width, height, weight, is_stackable, max_stack_layer, created_at, updated_at \
             FROM product_uom_conversions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductUomConversion>, AppError> {
        let product_id = product_id.map(|id| id.to_string());
        let uom_id = uom_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, ProductUomConversionRow>(
            "SELECT id, product_id, uom_id, conversion_rate, barcode, length, width, height, weight, is_stackable, max_stack_layer, created_at, updated_at \
             FROM product_uom_conversions \
             WHERE (? IS NULL OR product_id = ?) \
               AND (? IS NULL OR uom_id = ?) \
             ORDER BY created_at ASC, id ASC \
             LIMIT ? OFFSET ?",
        )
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

    async fn count(&self, product_id: Option<Uuid>, uom_id: Option<Uuid>) -> Result<u64, AppError> {
        let product_id = product_id.map(|id| id.to_string());
        let uom_id = uom_id.map(|id| id.to_string());

        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM product_uom_conversions \
             WHERE (? IS NULL OR product_id = ?) \
               AND (? IS NULL OR uom_id = ?)",
        )
        .bind(product_id.as_deref())
        .bind(product_id.as_deref())
        .bind(uom_id.as_deref())
        .bind(uom_id.as_deref())
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, conversion: &ProductUomConversion) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO product_uom_conversions (id, product_id, uom_id, conversion_rate, barcode, length, width, height, weight, is_stackable, max_stack_layer, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(conversion.id.to_string())
        .bind(conversion.product_id.to_string())
        .bind(conversion.uom_id.to_string())
        .bind(&conversion.conversion_rate)
        .bind(conversion.barcode.as_deref())
        .bind(&conversion.length)
        .bind(&conversion.width)
        .bind(&conversion.height)
        .bind(&conversion.weight)
        .bind(conversion.is_stackable)
        .bind(conversion.max_stack_layer)
        .bind(ts_to_sql(conversion.created_at))
        .bind(ts_to_sql(conversion.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "produk atau uom tidak ditemukan")
        })?;

        Ok(())
    }

    async fn update(&self, conversion: &ProductUomConversion) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE product_uom_conversions SET product_id = ?, uom_id = ?, conversion_rate = ?, barcode = ?, length = ?, width = ?, height = ?, weight = ?, is_stackable = ?, max_stack_layer = ?, updated_at = ? WHERE id = ?",
        )
        .bind(conversion.product_id.to_string())
        .bind(conversion.uom_id.to_string())
        .bind(&conversion.conversion_rate)
        .bind(conversion.barcode.as_deref())
        .bind(&conversion.length)
        .bind(&conversion.width)
        .bind(&conversion.height)
        .bind(&conversion.weight)
        .bind(conversion.is_stackable)
        .bind(conversion.max_stack_layer)
        .bind(ts_to_sql(conversion.updated_at))
        .bind(conversion.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "produk atau uom tidak ditemukan")
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found(
                "konversi satuan produk tidak ditemukan",
            ));
        }

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM product_uom_conversions WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found(
                "konversi satuan produk tidak ditemukan",
            ));
        }

        Ok(())
    }
}
