//! Implementasi [`CategoryRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::category::Category, infrastructure::models::CategoryRow,
    ports::category_repository::CategoryRepository,
};

/// Repository kategori berbasis pool MySQL bersama.
pub struct SqlxCategoryRepository {
    pool: MySqlPool,
}

impl SqlxCategoryRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl CategoryRepository for SqlxCategoryRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, AppError> {
        let row = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, name, description, parent_id, is_active, sort_order, created_at, updated_at \
             FROM categories WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Category>, AppError> {
        let rows = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, name, description, parent_id, is_active, sort_order, created_at, updated_at \
             FROM categories ORDER BY sort_order ASC, name ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM categories")
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }

    async fn create(&self, category: &Category) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO categories (id, name, description, parent_id, is_active, sort_order, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(category.id.to_string())
        .bind(&category.name)
        .bind(&category.description)
        .bind(category.parent_id.map(|value| value.to_string()))
        .bind(category.is_active)
        .bind(category.sort_order)
        .bind(ts_to_sql(category.created_at))
        .bind(ts_to_sql(category.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| map_foreign_key_violation(err, "kategori induk tidak ditemukan"))?;

        Ok(())
    }

    async fn update(&self, category: &Category) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE categories SET name = ?, description = ?, parent_id = ?, sort_order = ?, is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&category.name)
        .bind(&category.description)
        .bind(category.parent_id.map(|value| value.to_string()))
        .bind(category.sort_order)
        .bind(category.is_active)
        .bind(ts_to_sql(category.updated_at))
        .bind(category.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| map_foreign_key_violation(err, "kategori induk tidak ditemukan"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("kategori tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> = sqlx::query_scalar("SELECT id FROM categories WHERE id = ?")
            .bind(&id)
            .fetch_optional(&self.pool)
            .await?;
        if ada.is_none() {
            return Err(AppError::not_found("kategori tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE categories SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
