use crate::domain::point_exclusion::PointExclusion;
use crate::infrastructure::models::PointExclusionRow;
use crate::ports::point_exclusion_repository::PointExclusionRepository;
use shared::{error::AppError, time_conv::ts_to_sql, uow::UnitOfWork};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPointExclusionRepository {
    pool: MySqlPool,
}

impl SqlxPointExclusionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PointExclusionRepository for SqlxPointExclusionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PointExclusion>, AppError> {
        let row = sqlx::query_as::<_, PointExclusionRow>(
            "SELECT id, store_id, store_name, target_type, target_id, target_name, reason, \
             is_active, created_at, updated_at FROM loyalty_point_exclusions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        store_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PointExclusion>, AppError> {
        let rows = sqlx::query_as::<_, PointExclusionRow>(
            "SELECT id, store_id, store_name, target_type, target_id, target_name, reason, \
             is_active, created_at, updated_at FROM loyalty_point_exclusions \
             WHERE (? IS NULL OR store_id = ? OR store_id IS NULL) \
             ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(store_id.map(|u| u.to_string()))
        .bind(store_id.map(|u| u.to_string()))
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, uow: &mut UnitOfWork<'_>, pe: &PointExclusion) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO loyalty_point_exclusions (id, store_id, store_name, target_type, \
             target_id, target_name, reason, is_active, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(pe.id.to_string())
        .bind(pe.store_id.map(|u| u.to_string()))
        .bind(&pe.store_name)
        .bind(&pe.target_type)
        .bind(pe.target_id.to_string())
        .bind(&pe.target_name)
        .bind(&pe.reason)
        .bind(pe.is_active)
        .bind(ts_to_sql(pe.created_at))
        .bind(ts_to_sql(pe.updated_at))
        .execute(uow.conn())
        .await?;

        Ok(())
    }

    async fn set_active(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        active: bool,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE loyalty_point_exclusions SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ?",
        )
        .bind(active)
        .bind(id.to_string())
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("point exclusion tidak ditemukan"));
        }
        Ok(())
    }
}
