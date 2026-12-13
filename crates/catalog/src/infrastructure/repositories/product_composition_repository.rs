//! Implementasi [`ProductCompositionRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition, infrastructure::models::ProductCompositionRow,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Repository komposisi produk berbasis pool MySQL bersama.
pub struct SqlxProductCompositionRepository {
    pool: MySqlPool,
}

impl SqlxProductCompositionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductCompositionRepository for SqlxProductCompositionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductComposition>, AppError> {
        let row = sqlx::query_as::<_, ProductCompositionRow>(
            "SELECT id, parent_product_id, component_product_id, quantity, scrap_percentage, \
             uom_id, work_center_id, deleted_at, created_at \
             FROM product_compositions WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductComposition>, AppError> {
        let parent_product_id = parent_product_id.map(|id| id.to_string());
        let component_product_id = component_product_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, ProductCompositionRow>(
            "SELECT id, parent_product_id, component_product_id, quantity, scrap_percentage, \
             uom_id, work_center_id, deleted_at, created_at \
             FROM product_compositions \
             WHERE deleted_at IS NULL \
               AND (? IS NULL OR parent_product_id = ?) \
               AND (? IS NULL OR component_product_id = ?) \
             ORDER BY created_at ASC, id ASC \
             LIMIT ? OFFSET ?",
        )
        .bind(parent_product_id.as_deref())
        .bind(parent_product_id.as_deref())
        .bind(component_product_id.as_deref())
        .bind(component_product_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(
        &self,
        parent_product_id: Option<Uuid>,
        component_product_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        let parent_product_id = parent_product_id.map(|id| id.to_string());
        let component_product_id = component_product_id.map(|id| id.to_string());

        let total: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM product_compositions \
             WHERE deleted_at IS NULL \
               AND (? IS NULL OR parent_product_id = ?) \
               AND (? IS NULL OR component_product_id = ?)",
        )
        .bind(parent_product_id.as_deref())
        .bind(parent_product_id.as_deref())
        .bind(component_product_id.as_deref())
        .bind(component_product_id.as_deref())
        .fetch_one(&self.pool)
        .await?;

        Ok(total as u64)
    }

    async fn create(&self, composition: &ProductComposition) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO product_compositions \
             (id, parent_product_id, component_product_id, quantity, scrap_percentage, \
              uom_id, work_center_id, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(composition.id.to_string())
        .bind(composition.parent_product_id.to_string())
        .bind(composition.component_product_id.to_string())
        .bind(&composition.quantity)
        .bind(&composition.scrap_percentage)
        .bind(composition.uom_id.to_string())
        .bind(composition.work_center_id.map(|id| id.to_string()))
        .bind(ts_to_sql(composition.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(
                err,
                "produk, komponen, uom, atau work center tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn update(&self, composition: &ProductComposition) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE product_compositions SET parent_product_id = ?, component_product_id = ?, \
             quantity = ?, scrap_percentage = ?, uom_id = ?, work_center_id = ?, \
             updated_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(composition.parent_product_id.to_string())
        .bind(composition.component_product_id.to_string())
        .bind(&composition.quantity)
        .bind(&composition.scrap_percentage)
        .bind(composition.uom_id.to_string())
        .bind(composition.work_center_id.map(|id| id.to_string()))
        .bind(composition.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(
                err,
                "produk, komponen, uom, atau work center tidak ditemukan",
            )
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("komposisi produk tidak ditemukan"));
        }

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE product_compositions SET deleted_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("komposisi produk tidak ditemukan"));
        }

        Ok(())
    }
}
