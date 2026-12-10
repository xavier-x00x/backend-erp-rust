use crate::domain::stock_opname::StockOpname;
use crate::infrastructure::models::StockOpnameRow;
use crate::ports::stock_opname_repository::StockOpnameRepository;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxStockOpnameRepository {
    pool: MySqlPool,
}
impl SqlxStockOpnameRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StockOpnameRepository for SqlxStockOpnameRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockOpname>, AppError> {
        let row = sqlx::query_as::<_, StockOpnameRow>(
            "SELECT id, warehouse_id, product_id, physical_count, system_count, variance, checked_by, status, notes, created_at FROM stock_opnames WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockOpname>, AppError> {
        let rows = sqlx::query_as::<_, StockOpnameRow>(
            "SELECT id, warehouse_id, product_id, physical_count, system_count, variance, checked_by, status, notes, created_at FROM stock_opnames ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &StockOpname) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO stock_opnames (id, warehouse_id, product_id, physical_count, system_count, checked_by, status, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.warehouse_id.to_string())
        .bind(item.product_id.to_string())
        .bind(item.physical_count)
        .bind(item.system_count)
        .bind(item.checked_by.map(|v| v.to_string()))
        .bind(&item.status)
        .bind(&item.notes)
        .bind(ts_to_sql(item.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "gudang, produk, atau pengguna tidak ditemukan")
        })?;
        Ok(())
    }

    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<StockOpname>, AppError> {
        let row = sqlx::query_as::<_, StockOpnameRow>(
            "SELECT id, warehouse_id, product_id, physical_count, system_count, variance, checked_by, status, notes, created_at FROM stock_opnames WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &StockOpname,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE stock_opnames SET status = ?, checked_by = ? WHERE id = ?")
            .bind(&item.status)
            .bind(item.checked_by.map(|v| v.to_string()))
            .bind(item.id.to_string())
            .execute(uow.conn())
            .await?;
        Ok(())
    }
}
