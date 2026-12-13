use crate::domain::production_batch::{ProductionBatch, ProductionBatchOutput};
use crate::infrastructure::models::ProductionBatchRow;
use crate::ports::production_batch_repository::ProductionBatchRepository;
use bigdecimal::BigDecimal;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::{MySqlConnection, MySqlPool};
use uuid::Uuid;

pub struct SqlxProductionBatchRepository {
    pool: MySqlPool,
}
impl SqlxProductionBatchRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

async fn insert_batch(conn: &mut MySqlConnection, item: &ProductionBatch) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO production_batches (id, product_id, warehouse_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(item.id.to_string())
    .bind(item.product_id.to_string())
    .bind(item.warehouse_id.map(|v| v.to_string()))
    .bind(&item.batch_number)
    .bind(&item.quantity_planned)
    .bind(&item.quantity_produced)
    .bind(item.start_date.map(ts_to_sql))
    .bind(item.end_date.map(ts_to_sql))
    .bind(&item.status)
    .bind(item.work_center_id.map(|v| v.to_string()))
    .bind(&item.notes)
    .bind(ts_to_sql(item.created_at))
    .execute(&mut *conn)
    .await
    .map_err(|err| {
        map_write_violation(
            err,
            "nomor batch sudah dipakai",
            "produk atau work center tidak ditemukan",
        )
    })?;

    for output in &item.outputs {
        sqlx::query(
            "INSERT INTO production_batch_outputs (id, batch_id, product_id, product_name, planned_qty, actual_qty, uom_id, uom_code) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(output.id.to_string())
        .bind(output.batch_id.to_string())
        .bind(output.product_id.to_string())
        .bind(&output.product_name)
        .bind(&output.planned_qty)
        .bind(&output.actual_qty)
        .bind(output.uom_id.to_string())
        .bind(&output.uom_code)
        .execute(&mut *conn)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "output batch sudah dipakai",
                "produk atau uom output tidak ditemukan",
            )
        })?;
    }
    Ok(())
}

#[async_trait::async_trait]
impl ProductionBatchRepository for SqlxProductionBatchRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError> {
        let row = sqlx::query_as::<_, ProductionBatchRow>(
            "SELECT id, product_id, warehouse_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, notes, created_at FROM production_batches WHERE id = ?",
        )
        .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError> {
        let rows = sqlx::query_as::<_, ProductionBatchRow>(
            "SELECT id, product_id, warehouse_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, notes, created_at FROM production_batches ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<ProductionBatch>, AppError> {
        let row = sqlx::query_as::<_, ProductionBatchRow>(
            "SELECT id, product_id, warehouse_id, batch_number, quantity_planned, quantity_produced, start_date, end_date, status, work_center_id, notes, created_at FROM production_batches WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE production_batches SET status = ?, quantity_produced = ?, end_date = ? WHERE id = ?",
        )
        .bind(&item.status)
        .bind(&item.quantity_produced)
        .bind(item.end_date.map(ts_to_sql))
        .bind(item.id.to_string())
        .execute(uow.conn())
        .await?;
        Ok(())
    }

    async fn list_outputs(
        &self,
        uow: &mut UnitOfWork<'_>,
        batch_id: Uuid,
    ) -> Result<Vec<ProductionBatchOutput>, AppError> {
        #[derive(sqlx::FromRow)]
        struct OutputRow {
            id: String,
            batch_id: String,
            product_id: String,
            product_name: String,
            planned_qty: BigDecimal,
            actual_qty: BigDecimal,
            uom_id: String,
            uom_code: String,
        }
        let rows = sqlx::query_as::<_, OutputRow>(
            "SELECT id, batch_id, product_id, product_name, planned_qty, actual_qty, uom_id, uom_code \
             FROM production_batch_outputs WHERE batch_id = ? ORDER BY created_at ASC, id ASC",
        )
        .bind(batch_id.to_string())
        .fetch_all(uow.conn())
        .await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                Some(ProductionBatchOutput {
                    id: Uuid::parse_str(&row.id).ok()?,
                    batch_id: Uuid::parse_str(&row.batch_id).ok()?,
                    product_id: Uuid::parse_str(&row.product_id).ok()?,
                    product_name: row.product_name,
                    planned_qty: row.planned_qty,
                    actual_qty: row.actual_qty,
                    uom_id: Uuid::parse_str(&row.uom_id).ok()?,
                    uom_code: row.uom_code,
                })
            })
            .collect())
    }

    async fn set_output_actual_qty(
        &self,
        uow: &mut UnitOfWork<'_>,
        output_id: Uuid,
        actual_qty: BigDecimal,
    ) -> Result<(), AppError> {
        let result = sqlx::query("UPDATE production_batch_outputs SET actual_qty = ? WHERE id = ?")
            .bind(actual_qty)
            .bind(output_id.to_string())
            .execute(uow.conn())
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("output batch produksi tidak ditemukan"));
        }
        Ok(())
    }

    async fn list_components(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
    ) -> Result<Vec<(Uuid, BigDecimal, BigDecimal)>, AppError> {
        #[derive(sqlx::FromRow)]
        struct CompRow {
            component_product_id: String,
            quantity: BigDecimal,
            scrap_percentage: BigDecimal,
        }
        let rows = sqlx::query_as::<_, CompRow>(
            "SELECT component_product_id, quantity, scrap_percentage \
             FROM product_compositions \
             WHERE parent_product_id = ? AND deleted_at IS NULL",
        )
        .bind(product_id.to_string())
        .fetch_all(uow.conn())
        .await?;
        Ok(rows
            .into_iter()
            .filter_map(|r| {
                Uuid::parse_str(&r.component_product_id)
                    .ok()
                    .map(|id| (id, r.quantity, r.scrap_percentage))
            })
            .collect())
    }

    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        insert_batch(&mut conn, item).await
    }

    async fn create_in_uow(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError> {
        insert_batch(uow.conn(), item).await
    }
}
