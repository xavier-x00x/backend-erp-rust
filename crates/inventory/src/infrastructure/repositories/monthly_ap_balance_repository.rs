use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::infrastructure::models::MonthlyApBalanceRow;
use crate::ports::monthly_ap_balance_repository::MonthlyApBalanceRepository;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxMonthlyApBalanceRepository {
    pool: MySqlPool,
}
impl SqlxMonthlyApBalanceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl MonthlyApBalanceRepository for SqlxMonthlyApBalanceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<MonthlyApBalance>, AppError> {
        let row = sqlx::query_as::<_, MonthlyApBalanceRow>(
            "SELECT id, warehouse_id, month, total_amount, paid_amount, remaining_amount, created_at, updated_at FROM monthly_ap_balances WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<MonthlyApBalance>, AppError> {
        let rows = sqlx::query_as::<_, MonthlyApBalanceRow>(
            "SELECT id, warehouse_id, month, total_amount, paid_amount, remaining_amount, created_at, updated_at FROM monthly_ap_balances ORDER BY month DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &MonthlyApBalance) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO monthly_ap_balances (id, warehouse_id, month, total_amount, paid_amount, remaining_amount, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.warehouse_id.to_string())
        .bind(date_to_sql(item.month))
        .bind(item.total_amount.clone())
        .bind(item.paid_amount.clone())
        .bind(item.remaining_amount.clone())
        .bind(ts_to_sql(item.created_at))
        .bind(ts_to_sql(item.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "saldo bulan itu untuk gudang sudah ada",
                "gudang tidak ditemukan",
            )
        })?;
        Ok(())
    }
}
