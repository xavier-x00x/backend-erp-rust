use crate::domain::chart_of_account::ChartOfAccount;
use crate::infrastructure::models::ChartOfAccountRow;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxChartOfAccountRepository {
    pool: MySqlPool,
}
impl SqlxChartOfAccountRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ChartOfAccountRepository for SqlxChartOfAccountRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ChartOfAccount>, AppError> {
        let row = sqlx::query_as::<_, ChartOfAccountRow>(
            "SELECT id, code, name, type, is_active, parent_id, created_at, updated_at FROM chart_of_accounts WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ChartOfAccount>, AppError> {
        let rows = sqlx::query_as::<_, ChartOfAccountRow>(
            "SELECT id, code, name, type, is_active, parent_id, created_at, updated_at FROM chart_of_accounts ORDER BY code ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &ChartOfAccount) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO chart_of_accounts (id, code, name, type, is_active, parent_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(&item.code)
        .bind(&item.name)
        .bind(&item.account_type)
        .bind(item.is_active)
        .bind(item.parent_id.map(|v| v.to_string()))
        .bind(ts_to_sql(item.created_at))
        .bind(ts_to_sql(item.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(err, "kode akun sudah dipakai", "akun induk tidak ditemukan")
        })?;
        Ok(())
    }

    async fn update(&self, item: &ChartOfAccount) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE chart_of_accounts SET code = ?, name = ?, type = ?, parent_id = ?, \
             is_active = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&item.code)
        .bind(&item.name)
        .bind(&item.account_type)
        .bind(item.parent_id.map(|v| v.to_string()))
        .bind(item.is_active)
        .bind(ts_to_sql(item.updated_at))
        .bind(item.id.to_string())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(err, "kode akun sudah dipakai", "akun induk tidak ditemukan")
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("chart of account tidak ditemukan"));
        }

        Ok(())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError> {
        let id = id.to_string();

        // Cek keberadaan tanpa filter status: nonaktifkan ulang tetap sukses,
        // dan `NotFound` hanya untuk ID yang tidak ada. Jadi hasilnya tidak
        // bergantung pada hitungan baris yang berubah.
        let ada: Option<String> =
            sqlx::query_scalar("SELECT id FROM chart_of_accounts WHERE id = ?")
                .bind(&id)
                .fetch_optional(&self.pool)
                .await?;
        if ada.is_none() {
            return Err(AppError::not_found("chart of account tidak ditemukan"));
        }

        sqlx::query(
            "UPDATE chart_of_accounts SET is_active = ?, updated_at = CURRENT_TIMESTAMP(6) \
             WHERE id = ?",
        )
        .bind(active)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
