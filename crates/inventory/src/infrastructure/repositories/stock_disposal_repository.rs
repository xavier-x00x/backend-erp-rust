use crate::domain::stock_disposal::StockDisposal;
use crate::infrastructure::models::StockDisposalRow;
use crate::ports::stock_disposal_repository::StockDisposalRepository;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxStockDisposalRepository {
    pool: MySqlPool,
}
impl SqlxStockDisposalRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StockDisposalRepository for SqlxStockDisposalRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockDisposal>, AppError> {
        let row = sqlx::query_as::<_, StockDisposalRow>("SELECT id, warehouse_id, product_id, quantity, reason, reference_number, disposed_by, notes, created_at FROM stock_disposals WHERE id = ?")
            .bind(id.to_string()).fetch_optional(&self.pool).await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockDisposal>, AppError> {
        let rows = sqlx::query_as::<_, StockDisposalRow>("SELECT id, warehouse_id, product_id, quantity, reason, reference_number, disposed_by, notes, created_at FROM stock_disposals ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?")
            .bind(i64::from(limit)).bind(i64::from(offset)).fetch_all(&self.pool).await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &StockDisposal,
    ) -> Result<(), AppError> {
        sqlx::query("INSERT INTO stock_disposals (id, warehouse_id, product_id, quantity, reason, reference_number, disposed_by, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(item.id.to_string()).bind(item.warehouse_id.to_string()).bind(item.product_id.to_string())
            .bind(item.quantity).bind(&item.reason).bind(&item.reference_number)
            .bind(item.disposed_by.map(|v| v.to_string())).bind(&item.notes)
            .bind(ts_to_sql(item.created_at)).execute(uow.conn()).await
            .map_err(|err| {
                map_foreign_key_violation(err, "gudang, produk, atau pengguna tidak ditemukan")
            })?;
        Ok(())
    }
}
