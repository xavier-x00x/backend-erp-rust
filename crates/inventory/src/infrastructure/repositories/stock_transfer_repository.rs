use crate::infrastructure::models::{StockTransferItemRow, StockTransferRow};
use crate::{
    domain::stock_transfer::{StockTransfer, StockTransferItem},
    ports::stock_transfer_repository::StockTransferRepository,
};
use shared::{error::AppError, time_conv::ts_to_sql, uow::UnitOfWork};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxStockTransferRepository {
    pool: MySqlPool,
}

impl SqlxStockTransferRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StockTransferRepository for SqlxStockTransferRepository {
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        transfer: &StockTransfer,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO stock_transfers (id, transfer_number, from_warehouse_id, to_warehouse_id, transfer_date, transfer_type, status, driver_name, vehicle_number, notes, parent_transfer_id, shipped_at, shipped_by_id, received_at, received_by_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(transfer.id.to_string())
        .bind(&transfer.transfer_number)
        .bind(transfer.from_warehouse_id.to_string())
        .bind(transfer.to_warehouse_id.to_string())
        .bind(ts_to_sql(transfer.transfer_date))
        .bind(&transfer.transfer_type)
        .bind(&transfer.status)
        .bind(&transfer.driver_name)
        .bind(&transfer.vehicle_number)
        .bind(&transfer.notes)
        .bind(transfer.parent_transfer_id.map(|u| u.to_string()))
        .bind(transfer.shipped_at.map(ts_to_sql))
        .bind(transfer.shipped_by_id.map(|u| u.to_string()))
        .bind(transfer.received_at.map(ts_to_sql))
        .bind(transfer.received_by_id.map(|u| u.to_string()))
        .bind(ts_to_sql(transfer.created_at))
        .bind(ts_to_sql(transfer.updated_at))
        .execute(uow.conn())
        .await?;

        for item in &transfer.items {
            sqlx::query(
                "INSERT INTO stock_transfer_items (id, transfer_id, product_id, product_name, uom_id, uom_code, qty_requested, qty_sent, qty_received, qty_damaged, qty_lost, qty_over, expiry_date, batch_number, return_reason, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(item.transfer_id.to_string())
            .bind(item.product_id.to_string())
            .bind(&item.product_name)
            .bind(item.uom_id.to_string())
            .bind(&item.uom_code)
            .bind(&item.qty_requested)
            .bind(&item.qty_sent)
            .bind(&item.qty_received)
            .bind(&item.qty_damaged)
            .bind(&item.qty_lost)
            .bind(&item.qty_over)
            .bind(item.expiry_date.map(ts_to_sql))
            .bind(&item.batch_number)
            .bind(&item.return_reason)
            .bind(&item.notes)
            .bind(ts_to_sql(item.created_at))
            .bind(ts_to_sql(item.updated_at))
            .execute(uow.conn())
            .await?;
        }
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockTransfer>, AppError> {
        let row: Option<StockTransferRow> = sqlx::query_as(
            "SELECT id, transfer_number, from_warehouse_id, to_warehouse_id, transfer_date, transfer_type, status, driver_name, vehicle_number, notes, parent_transfer_id, shipped_at, shipped_by_id, received_at, received_by_id, created_at, updated_at FROM stock_transfers WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        let transfer = row_to_transfer(row).await?;
        // load items
        let items = load_items(&self.pool, transfer.id).await?;
        let mut t = transfer;
        t.items = items;
        Ok(Some(t))
    }

    async fn list(&self) -> Result<Vec<StockTransfer>, AppError> {
        let rows: Vec<StockTransferRow> = sqlx::query_as(
            "SELECT id, transfer_number, from_warehouse_id, to_warehouse_id, transfer_date, transfer_type, status, driver_name, vehicle_number, notes, parent_transfer_id, shipped_at, shipped_by_id, received_at, received_by_id, created_at, updated_at FROM stock_transfers ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            let mut t = row_to_transfer(row).await?;
            t.items = load_items(&self.pool, t.id).await?;
            result.push(t);
        }
        Ok(result)
    }

    async fn list_filtered(
        &self,
        filter: &crate::domain::report_filter::StockTransferListFilter,
    ) -> Result<(Vec<StockTransfer>, u64), AppError> {
        let wh = filter.warehouse_id.map(|v| v.to_string());
        let rows: Vec<StockTransferRow> = sqlx::query_as(
            "SELECT id, transfer_number, from_warehouse_id, to_warehouse_id, transfer_date, transfer_type, status, driver_name, vehicle_number, notes, parent_transfer_id, shipped_at, shipped_by_id, received_at, received_by_id, created_at, updated_at FROM stock_transfers \
             WHERE (? IS NULL OR from_warehouse_id = ? OR to_warehouse_id = ?) \
             AND (? IS NULL OR status = ?) \
             AND (? IS NULL OR transfer_date >= ?) \
             AND (? IS NULL OR transfer_date <= ?) \
             ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(wh.clone())
        .bind(wh.clone())
        .bind(wh)
        .bind(filter.status.clone())
        .bind(filter.status.clone())
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(i64::from(filter.limit().unwrap_or(u32::MAX)))
        .bind(i64::from(filter.offset()))
        .fetch_all(&self.pool)
        .await?;

        let wh = filter.warehouse_id.map(|v| v.to_string());
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM stock_transfers \
             WHERE (? IS NULL OR from_warehouse_id = ? OR to_warehouse_id = ?) \
             AND (? IS NULL OR status = ?) \
             AND (? IS NULL OR transfer_date >= ?) \
             AND (? IS NULL OR transfer_date <= ?)",
        )
        .bind(wh.clone())
        .bind(wh.clone())
        .bind(wh)
        .bind(filter.status.clone())
        .bind(filter.status.clone())
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .fetch_one(&self.pool)
        .await?;

        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let mut t = row_to_transfer(row).await?;
            t.items = load_items(&self.pool, t.id).await?;
            items.push(t);
        }
        Ok((items, total.max(0) as u64))
    }

    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        transfer: &StockTransfer,
    ) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE stock_transfers SET transfer_number=?, from_warehouse_id=?, to_warehouse_id=?, transfer_date=?, transfer_type=?, status=?, driver_name=?, vehicle_number=?, notes=?, parent_transfer_id=?, shipped_at=?, shipped_by_id=?, received_at=?, received_by_id=?, updated_at=? WHERE id=?",
        )
        .bind(&transfer.transfer_number)
        .bind(transfer.from_warehouse_id.to_string())
        .bind(transfer.to_warehouse_id.to_string())
        .bind(ts_to_sql(transfer.transfer_date))
        .bind(&transfer.transfer_type)
        .bind(&transfer.status)
        .bind(&transfer.driver_name)
        .bind(&transfer.vehicle_number)
        .bind(&transfer.notes)
        .bind(transfer.parent_transfer_id.map(|u| u.to_string()))
        .bind(transfer.shipped_at.map(ts_to_sql))
        .bind(transfer.shipped_by_id.map(|u| u.to_string()))
        .bind(transfer.received_at.map(ts_to_sql))
        .bind(transfer.received_by_id.map(|u| u.to_string()))
        .bind(ts_to_sql(transfer.updated_at))
        .bind(transfer.id.to_string())
        .execute(uow.conn())
        .await?;

        // replace items: delete then insert
        sqlx::query("DELETE FROM stock_transfer_items WHERE transfer_id = ?")
            .bind(transfer.id.to_string())
            .execute(uow.conn())
            .await?;
        for item in &transfer.items {
            sqlx::query(
                "INSERT INTO stock_transfer_items (id, transfer_id, product_id, product_name, uom_id, uom_code, qty_requested, qty_sent, qty_received, qty_damaged, qty_lost, qty_over, expiry_date, batch_number, return_reason, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(item.transfer_id.to_string())
            .bind(item.product_id.to_string())
            .bind(&item.product_name)
            .bind(item.uom_id.to_string())
            .bind(&item.uom_code)
            .bind(&item.qty_requested)
            .bind(&item.qty_sent)
            .bind(&item.qty_received)
            .bind(&item.qty_damaged)
            .bind(&item.qty_lost)
            .bind(&item.qty_over)
            .bind(item.expiry_date.map(ts_to_sql))
            .bind(&item.batch_number)
            .bind(&item.return_reason)
            .bind(&item.notes)
            .bind(ts_to_sql(item.created_at))
            .bind(ts_to_sql(item.updated_at))
            .execute(uow.conn())
            .await?;
        }
        Ok(())
    }
}

async fn row_to_transfer(row: StockTransferRow) -> Result<StockTransfer, AppError> {
    use shared::time_conv::sql_to_ts;
    Ok(StockTransfer {
        id: Uuid::parse_str(&row.id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id tidak valid")))?,
        transfer_number: row.transfer_number,
        from_warehouse_id: Uuid::parse_str(&row.from_warehouse_id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("from wh tidak valid")))?,
        to_warehouse_id: Uuid::parse_str(&row.to_warehouse_id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("to wh tidak valid")))?,
        transfer_date: sql_to_ts(row.transfer_date)?,
        transfer_type: row.transfer_type,
        status: row.status,
        driver_name: row.driver_name,
        vehicle_number: row.vehicle_number,
        notes: row.notes,
        parent_transfer_id: row
            .parent_transfer_id
            .and_then(|s| Uuid::parse_str(&s).ok()),
        shipped_at: row.shipped_at.map(sql_to_ts).transpose()?,
        shipped_by_id: row.shipped_by_id.and_then(|s| Uuid::parse_str(&s).ok()),
        received_at: row.received_at.map(sql_to_ts).transpose()?,
        received_by_id: row.received_by_id.and_then(|s| Uuid::parse_str(&s).ok()),
        items: vec![],
        created_at: sql_to_ts(row.created_at)?,
        updated_at: sql_to_ts(row.updated_at)?,
    })
}

async fn load_items(
    pool: &MySqlPool,
    transfer_id: Uuid,
) -> Result<Vec<StockTransferItem>, AppError> {
    use shared::time_conv::sql_to_ts;
    let rows: Vec<StockTransferItemRow> = sqlx::query_as(
        "SELECT id, transfer_id, product_id, product_name, uom_id, uom_code, qty_requested, qty_sent, qty_received, qty_damaged, qty_lost, qty_over, expiry_date, batch_number, return_reason, notes, created_at, updated_at FROM stock_transfer_items WHERE transfer_id = ?",
    )
    .bind(transfer_id.to_string())
    .fetch_all(pool)
    .await?;

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        result.push(StockTransferItem {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("item id tidak valid")))?,
            transfer_id: Uuid::parse_str(&row.transfer_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("transfer id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            product_name: row.product_name,
            uom_id: Uuid::parse_str(&row.uom_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("uom id tidak valid")))?,
            uom_code: row.uom_code,
            qty_requested: row.qty_requested,
            qty_sent: row.qty_sent,
            qty_received: row.qty_received,
            qty_damaged: row.qty_damaged,
            qty_lost: row.qty_lost,
            qty_over: row.qty_over,
            expiry_date: row.expiry_date.map(sql_to_ts).transpose()?,
            batch_number: row.batch_number,
            return_reason: row.return_reason,
            notes: row.notes,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        });
    }
    Ok(result)
}
