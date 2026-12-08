use crate::domain::work_center::WorkCenter;
use crate::infrastructure::models::WorkCenterRow;
use crate::ports::work_center_repository::WorkCenterRepository;
use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxWorkCenterRepository {
    pool: MySqlPool,
}
impl SqlxWorkCenterRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl WorkCenterRepository for SqlxWorkCenterRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WorkCenter>, AppError> {
        let row = sqlx::query_as::<_, WorkCenterRow>("SELECT id, code, name, description, is_active, created_at, updated_at FROM work_centers WHERE id = ?")
            .bind(id.to_string()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn find_by_code(&self, code: &str) -> Result<Option<WorkCenter>, AppError> {
        let row = sqlx::query_as::<_, WorkCenterRow>("SELECT id, code, name, description, is_active, created_at, updated_at FROM work_centers WHERE code = ? LIMIT 1")
            .bind(code.trim()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<WorkCenter>, AppError> {
        let rows = sqlx::query_as::<_, WorkCenterRow>("SELECT id, code, name, description, is_active, created_at, updated_at FROM work_centers ORDER BY name ASC, id ASC LIMIT ? OFFSET ?")
            .bind(i64::from(limit)).bind(i64::from(offset)).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM work_centers")
            .fetch_one(&self.pool)
            .await?;
        Ok(total as u64)
    }
    async fn create(&self, item: &WorkCenter) -> Result<(), AppError> {
        sqlx::query("INSERT INTO work_centers (id, code, name, description, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(item.id.to_string()).bind(&item.code).bind(&item.name).bind(&item.description).bind(item.is_active)
            .bind(ts_to_sql(item.created_at)).bind(ts_to_sql(item.updated_at)).execute(&self.pool).await?;
        Ok(())
    }
    async fn update(&self, item: &WorkCenter) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE work_centers SET code = ?, name = ?, description = ?, is_active = ?, updated_at = ? WHERE id = ?")
            .bind(&item.code).bind(&item.name).bind(&item.description).bind(item.is_active).bind(ts_to_sql(item.updated_at)).bind(item.id.to_string())
            .execute(&self.pool).await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("work center tidak ditemukan"));
        }
        Ok(())
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM work_centers WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("work center tidak ditemukan"));
        }
        Ok(())
    }
}
