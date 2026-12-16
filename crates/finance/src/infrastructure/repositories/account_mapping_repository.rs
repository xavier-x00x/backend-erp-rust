use crate::domain::account_mapping::AccountMapping;
use crate::infrastructure::models::AccountMappingRow;
use crate::ports::account_mapping_repository::AccountMappingRepository;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxAccountMappingRepository {
    pool: MySqlPool,
}
impl SqlxAccountMappingRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl AccountMappingRepository for SqlxAccountMappingRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<AccountMapping>, AppError> {
        let row = sqlx::query_as::<_, AccountMappingRow>(
            "SELECT id, from_account_id, to_account_id, description, store_id, is_active, created_at FROM account_mappings WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<AccountMapping>, AppError> {
        let rows = sqlx::query_as::<_, AccountMappingRow>(
            "SELECT id, from_account_id, to_account_id, description, store_id, is_active, created_at FROM account_mappings ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &AccountMapping) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO account_mappings (id, from_account_id, to_account_id, description, store_id, is_active, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.from_account_id.to_string())
        .bind(item.to_account_id.to_string())
        .bind(&item.description)
        .bind(item.store_id.map(|id| id.to_string()))
        .bind(item.is_active)
        .bind(ts_to_sql(item.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "akun asal atau akun tujuan tidak ditemukan")
        })?;
        Ok(())
    }
}
