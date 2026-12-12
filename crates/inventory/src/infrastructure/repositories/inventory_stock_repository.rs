use crate::infrastructure::models::InventoryStockRow;
use crate::{
    domain::inventory_stock::InventoryStock,
    ports::inventory_stock_repository::InventoryStockRepository,
};
use bigdecimal::BigDecimal;
use shared::{
    error::AppError,
    time_conv::{sql_to_ts, ts_to_sql},
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxInventoryStockRepository {
    pool: MySqlPool,
}

impl SqlxInventoryStockRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl InventoryStockRepository for SqlxInventoryStockRepository {
    async fn find_by_warehouse_and_product(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<InventoryStock>, AppError> {
        let row: Option<InventoryStockRow> = sqlx::query_as(
            "SELECT id, warehouse_id, product_id, quantity, reserved_qty, average_buy_price, last_audit_at, created_at, updated_at FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        Ok(Some(InventoryStock {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id tidak valid")))?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("wh tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("prod tidak valid")))?,
            quantity: row.quantity,
            reserved_qty: row.reserved_qty,
            average_buy_price: row.average_buy_price,
            last_audit_at: row.last_audit_at.map(sql_to_ts).transpose()?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        }))
    }

    async fn deduct_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        warehouse_id: Uuid,
        product_id: Uuid,
        qty: i32,
    ) -> Result<(), AppError> {
        if qty < 1 {
            return Err(AppError::validation("jumlah minimal 1"));
        }
        let current: Option<i32> = sqlx::query_scalar(
            "SELECT quantity FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ? FOR UPDATE",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        match current {
            None => return Err(AppError::validation("stok tidak ditemukan di gudang")),
            Some(q) if q < qty => return Err(AppError::conflict("stok tidak cukup")),
            _ => {}
        }

        sqlx::query(
            "UPDATE inventory_stocks SET quantity = quantity - ?, updated_at = CURRENT_TIMESTAMP(6) WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(qty)
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .execute(uow.conn())
        .await?;
        Ok(())
    }

    async fn update_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        warehouse_id: Uuid,
        product_id: Uuid,
        qty: i32,
        net_unit_price: BigDecimal,
    ) -> Result<(), AppError> {
        // Ambil stok lama (dengan lock) untuk hitung moving average.
        let existing: Option<(i32, bigdecimal::BigDecimal)> = sqlx::query_as(
            "SELECT quantity, average_buy_price FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ? FOR UPDATE",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        match existing {
            None => {
                let id = Uuid::now_v7();
                let now = ts_to_sql(jiff::Timestamp::now());
                sqlx::query(
                    "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, reserved_qty, average_buy_price, created_at, updated_at) VALUES (?, ?, ?, ?, 0, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(warehouse_id.to_string())
                .bind(product_id.to_string())
                .bind(qty)
                .bind(net_unit_price.to_string())
                .bind(now)
                .bind(now)
                .execute(uow.conn())
                .await?;
            }
            Some((old_qty, old_price)) => {
                let new_qty = old_qty + qty;
                // Moving average; keep old price when incoming price is 0.
                let incoming_price = if net_unit_price == 0 {
                    old_price.clone()
                } else {
                    net_unit_price.clone()
                };
                let new_price = if new_qty > 0 {
                    (old_price.clone() * BigDecimal::from(old_qty)
                        + incoming_price * BigDecimal::from(qty))
                        / BigDecimal::from(new_qty)
                } else {
                    old_price
                };
                sqlx::query(
                    "UPDATE inventory_stocks SET quantity = quantity + ?, average_buy_price = ?, updated_at = CURRENT_TIMESTAMP(6) WHERE warehouse_id = ? AND product_id = ?",
                )
                .bind(qty)
                .bind(new_price.to_string())
                .bind(warehouse_id.to_string())
                .bind(product_id.to_string())
                .execute(uow.conn())
                .await?;
            }
        }
        Ok(())
    }

    async fn save(&self, uow: &mut UnitOfWork<'_>, stock: &InventoryStock) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO inventory_stocks (id, warehouse_id, product_id, quantity, reserved_qty, average_buy_price, last_audit_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(stock.id.to_string())
        .bind(stock.warehouse_id.to_string())
        .bind(stock.product_id.to_string())
        .bind(stock.quantity)
        .bind(stock.reserved_qty)
        .bind(stock.average_buy_price.to_string())
        .bind(stock.last_audit_at.map(ts_to_sql))
        .bind(ts_to_sql(stock.created_at))
        .bind(ts_to_sql(stock.updated_at))
        .execute(uow.conn())
        .await?;
        Ok(())
    }
}
