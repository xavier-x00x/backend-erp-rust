use crate::domain::warehouse::Warehouse;
use crate::infrastructure::models::WarehouseRow;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxWarehouseRepository {
    pool: MySqlPool,
}
impl SqlxWarehouseRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl WarehouseRepository for SqlxWarehouseRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, AppError> {
        let row = sqlx::query_as::<_, WarehouseRow>("SELECT id, store_id, code, name, is_active, created_at, updated_at FROM warehouses WHERE id = ?")
            .bind(id.to_string()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, AppError> {
        let row = sqlx::query_as::<_, WarehouseRow>("SELECT id, store_id, code, name, is_active, created_at, updated_at FROM warehouses WHERE code = ? LIMIT 1")
            .bind(code.trim()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<Warehouse>, AppError> {
        let rows = sqlx::query_as::<_, WarehouseRow>("SELECT id, store_id, code, name, is_active, created_at, updated_at FROM warehouses ORDER BY name ASC, id ASC LIMIT ? OFFSET ?")
            .bind(i64::from(limit)).bind(i64::from(offset)).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn list_by_store(&self, store_id: Uuid) -> Result<Vec<Warehouse>, AppError> {
        let rows = sqlx::query_as::<_, WarehouseRow>("SELECT id, store_id, code, name, is_active, created_at, updated_at FROM warehouses WHERE store_id = ? ORDER BY name ASC, id ASC")
            .bind(store_id.to_string()).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn count(&self) -> Result<u64, AppError> {
        let total: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM warehouses")
            .fetch_one(&self.pool)
            .await?;
        Ok(total as u64)
    }
    async fn create(&self, warehouse: &Warehouse) -> Result<(), AppError> {
        sqlx::query("INSERT INTO warehouses (id, store_id, code, name, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(warehouse.id.to_string())
            .bind(warehouse.store_id.map(|id| id.to_string()))
            .bind(&warehouse.code).bind(&warehouse.name).bind(warehouse.is_active)
            .bind(ts_to_sql(warehouse.created_at)).bind(ts_to_sql(warehouse.updated_at))
            .execute(&self.pool).await
            .map_err(|err| {
                map_write_violation(err, "kode gudang sudah dipakai", "toko tidak ditemukan")
            })?;
        Ok(())
    }
    async fn update(&self, warehouse: &Warehouse) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE warehouses SET store_id = ?, code = ?, name = ?, is_active = ?, updated_at = ? WHERE id = ?")
            .bind(warehouse.store_id.map(|id| id.to_string()))
            .bind(&warehouse.code).bind(&warehouse.name).bind(warehouse.is_active).bind(ts_to_sql(warehouse.updated_at)).bind(warehouse.id.to_string())
            .execute(&self.pool).await
            .map_err(|err| {
                map_write_violation(err, "kode gudang sudah dipakai", "toko tidak ditemukan")
            })?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("gudang tidak ditemukan"));
        }
        Ok(())
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM warehouses WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("gudang tidak ditemukan"));
        }
        Ok(())
    }
}
