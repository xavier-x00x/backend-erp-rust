use crate::domain::stock_adjustment::StockAdjustment;
use crate::infrastructure::models::StockAdjustmentRow;
use crate::ports::stock_adjustment_repository::StockAdjustmentRepository;
use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxStockAdjustmentRepository {
    pool: MySqlPool,
}
impl SqlxStockAdjustmentRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StockAdjustmentRepository for SqlxStockAdjustmentRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockAdjustment>, AppError> {
        let row = sqlx::query_as::<_, StockAdjustmentRow>("SELECT id, warehouse_id, product_id, quantity, reason, reference_number, adjusted_by, notes, created_at FROM stock_adjustments WHERE id = ?")
            .bind(id.to_string()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockAdjustment>, AppError> {
        let rows = sqlx::query_as::<_, StockAdjustmentRow>("SELECT id, warehouse_id, product_id, quantity, reason, reference_number, adjusted_by, notes, created_at FROM stock_adjustments ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?")
            .bind(i64::from(limit)).bind(i64::from(offset)).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 =
            sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM stock_adjustments")
                .fetch_one(&self.pool)
                .await?;
        Ok(total as u64)
    }
    async fn create(&self, item: &StockAdjustment) -> Result<(), AppError> {
        sqlx::query("INSERT INTO stock_adjustments (id, warehouse_id, product_id, quantity, reason, reference_number, adjusted_by, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(item.id.to_string()).bind(item.warehouse_id.to_string()).bind(item.product_id.to_string())
            .bind(item.quantity).bind(&item.reason).bind(&item.reference_number)
            .bind(item.adjusted_by.map(|v| v.to_string())).bind(&item.notes)
            .bind(ts_to_sql(item.created_at)).execute(&self.pool).await?;
        Ok(())
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM stock_adjustments WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("stock adjustment tidak ditemukan"));
        }
        Ok(())
    }
}
