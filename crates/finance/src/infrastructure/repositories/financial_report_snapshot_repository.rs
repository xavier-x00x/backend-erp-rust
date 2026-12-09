use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::infrastructure::models::FinancialReportSnapshotRow;
use crate::ports::financial_report_snapshot_repository::FinancialReportSnapshotRepository;
use shared::{
    error::{AppError, is_foreign_key_violation},
    time_conv::{date_to_sql, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxFinancialReportSnapshotRepository {
    pool: MySqlPool,
}
impl SqlxFinancialReportSnapshotRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl FinancialReportSnapshotRepository for SqlxFinancialReportSnapshotRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<FinancialReportSnapshot>, AppError> {
        let row = sqlx::query_as::<_, FinancialReportSnapshotRow>(
            "SELECT id, report_type, period_start, period_end, generated_by, generated_at, data FROM financial_report_snapshots WHERE id = ?",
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
    ) -> Result<Vec<FinancialReportSnapshot>, AppError> {
        let rows = sqlx::query_as::<_, FinancialReportSnapshotRow>(
            "SELECT id, report_type, period_start, period_end, generated_by, generated_at, data FROM financial_report_snapshots ORDER BY generated_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &FinancialReportSnapshot) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO financial_report_snapshots (id, report_type, period_start, period_end, generated_by, generated_at, data) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(&item.report_type)
        .bind(date_to_sql(item.period_start))
        .bind(date_to_sql(item.period_end))
        .bind(item.generated_by.map(|v| v.to_string()))
        .bind(ts_to_sql(item.generated_at))
        .bind(item.data.clone())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if is_foreign_key_violation(&err) {
                AppError::validation("pengguna tidak ditemukan")
            } else {
                err.into()
            }
        })?;
        Ok(())
    }
}
