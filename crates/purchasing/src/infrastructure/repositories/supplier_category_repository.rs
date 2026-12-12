use crate::{
    domain::supplier_category::SupplierCategory, infrastructure::models::SupplierCategoryRow,
    ports::supplier_category_repository::SupplierCategoryRepository,
};
use shared::{error::map_unique_violation, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxSupplierCategoryRepository {
    pool: MySqlPool,
}

impl SqlxSupplierCategoryRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl SupplierCategoryRepository for SqlxSupplierCategoryRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<SupplierCategory>, shared::error::AppError> {
        let row = sqlx::query_as::<_, SupplierCategoryRow>(
            "SELECT id, name, description, is_active, created_at, updated_at \
             FROM supplier_categories WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<SupplierCategory>, shared::error::AppError> {
        let rows = sqlx::query_as::<_, SupplierCategoryRow>(
            "SELECT id, name, description, is_active, created_at, updated_at \
             FROM supplier_categories ORDER BY name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, category: &SupplierCategory) -> Result<(), shared::error::AppError> {
        sqlx::query(
            "INSERT INTO supplier_categories (id, name, description, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(category.id.to_string())
        .bind(&category.name)
        .bind(&category.description)
        .bind(category.is_active)
        .bind(ts_to_sql(category.created_at))
        .bind(ts_to_sql(category.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "nama kategori supplier sudah dipakai"))?;

        Ok(())
    }

    async fn update(&self, category: &SupplierCategory) -> Result<(), shared::error::AppError> {
        let result = sqlx::query(
            "UPDATE supplier_categories SET name = ?, description = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&category.name)
        .bind(&category.description)
        .bind(category.is_active)
        .bind(ts_to_sql(category.updated_at))
        .bind(category.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_unique_violation(err, "nama kategori supplier sudah dipakai"))?;

        if result.rows_affected() == 0 {
            return Err(shared::error::AppError::not_found(
                "kategori supplier tidak ditemukan",
            ));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), shared::error::AppError> {
        let id = id.to_string();

        shared::database::ensure_exists(
            &self.pool,
            "supplier_categories",
            &id,
            "kategori supplier tidak ditemukan",
        )
        .await?;

        sqlx::query(
            "UPDATE supplier_categories SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
