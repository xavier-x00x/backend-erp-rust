use crate::domain::store::Store;
use crate::infrastructure::models::StoreRow;
use crate::ports::store_repository::StoreRepository;
use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxStoreRepository {
    pool: MySqlPool,
}
impl SqlxStoreRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StoreRepository for SqlxStoreRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Store>, AppError> {
        let row = sqlx::query_as::<_, StoreRow>("SELECT id, code, name, address, is_active, created_at, updated_at FROM stores WHERE id = ?")
            .bind(id.to_string()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn find_by_code(&self, code: &str) -> Result<Option<Store>, AppError> {
        let row = sqlx::query_as::<_, StoreRow>("SELECT id, code, name, address, is_active, created_at, updated_at FROM stores WHERE code = ? LIMIT 1")
            .bind(code.trim()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Store>, AppError> {
        let rows = sqlx::query_as::<_, StoreRow>("SELECT id, code, name, address, is_active, created_at, updated_at FROM stores ORDER BY name ASC, id ASC LIMIT ? OFFSET ?")
            .bind(i64::from(limit)).bind(i64::from(offset)).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM stores")
            .fetch_one(&self.pool)
            .await?;
        Ok(total as u64)
    }
    async fn create(&self, store: &Store) -> Result<(), AppError> {
        sqlx::query("INSERT INTO stores (id, code, name, address, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(store.id.to_string()).bind(&store.code).bind(&store.name).bind(&store.address).bind(store.is_active)
            .bind(ts_to_sql(store.created_at)).bind(ts_to_sql(store.updated_at)).execute(&self.pool).await
            .map_err(|err| map_unique_violation(err, "kode toko sudah dipakai"))?;
        Ok(())
    }
    async fn update(&self, store: &Store) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE stores SET code = ?, name = ?, address = ?, is_active = ?, updated_at = ? WHERE id = ?")
            .bind(&store.code).bind(&store.name).bind(&store.address).bind(store.is_active).bind(ts_to_sql(store.updated_at)).bind(store.id.to_string())
            .execute(&self.pool).await
            .map_err(|err| map_unique_violation(err, "kode toko sudah dipakai"))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("toko tidak ditemukan"));
        }
        Ok(())
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM stores WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("toko tidak ditemukan"));
        }
        Ok(())
    }
}
