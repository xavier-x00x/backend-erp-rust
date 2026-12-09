use crate::domain::production_batch::ProductionBatch;
use crate::infrastructure::models::ProductionBatchRow;
use crate::ports::production_batch_repository::ProductionBatchRepository;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxProductionBatchRepository {
    pool: MySqlPool,
}
impl SqlxProductionBatchRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductionBatchRepository for SqlxProductionBatchRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError> {
        let row = sqlx::query_as::<_, ProductionBatchRow>(
            "SELECT id, product_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, created_at FROM production_batches WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError> {
        let rows = sqlx::query_as::<_, ProductionBatchRow>(
            "SELECT id, product_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, created_at FROM production_batches ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO production_batches (id, product_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.product_id.to_string())
        .bind(&item.batch_number)
        .bind(item.quantity_planned)
        .bind(item.quantity_produced)
        .bind(item.start_date.map(ts_to_sql))
        .bind(item.end_date.map(ts_to_sql))
        .bind(&item.status)
        .bind(item.work_center_id.map(|v| v.to_string()))
        .bind(ts_to_sql(item.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor batch sudah dipakai",
                "produk atau work center tidak ditemukan",
            )
        })?;
        Ok(())
    }
}
