use crate::domain::pos_return::{PosReturn, PosReturnItem};
use crate::infrastructure::models::{PosReturnItemRow, PosReturnRow};
use crate::ports::pos_return_repository::PosReturnRepository;
use bigdecimal::BigDecimal;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPosReturnRepository {
    pool: MySqlPool,
}

impl SqlxPosReturnRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PosReturnRepository for SqlxPosReturnRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<(PosReturn, Vec<PosReturnItem>)>, AppError> {
        let row = sqlx::query_as::<_, PosReturnRow>(
            "SELECT id, pos_session_id, store_id, customer_id, pos_invoice_id, reason, total_amount, \
             status, created_at FROM pos_returns WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        let pos_return: PosReturn = row.try_into()?;

        let item_rows = sqlx::query_as::<_, PosReturnItemRow>(
            "SELECT id, pos_return_id, product_id, quantity, refund_amount \
             FROM pos_return_items WHERE pos_return_id = ? ORDER BY id ASC",
        )
        .bind(id.to_string())
        .fetch_all(&self.pool)
        .await?;
        let items = item_rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<PosReturnItem>, AppError>>()?;

        Ok(Some((pos_return, items)))
    }

    async fn list_by_invoice(
        &self,
        invoice_id: Uuid,
    ) -> Result<Vec<(PosReturn, Vec<PosReturnItem>)>, AppError> {
        let rows = sqlx::query_as::<_, PosReturnRow>(
            "SELECT id, pos_session_id, store_id, customer_id, pos_invoice_id, reason, total_amount, \
             status, created_at FROM pos_returns WHERE pos_invoice_id = ? \
             ORDER BY created_at ASC, id ASC",
        )
        .bind(invoice_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let returns: Vec<PosReturn> = rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<PosReturn>, AppError>>()?;

        if returns.is_empty() {
            return Ok(Vec::new());
        }

        // Ambil semua item retur dalam satu query (hindari N+1).
        let placeholders = returns.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let sql = format!(
            "SELECT id, pos_return_id, product_id, quantity, refund_amount \
             FROM pos_return_items WHERE pos_return_id IN ({placeholders}) \
             ORDER BY pos_return_id ASC, id ASC"
        );
        let mut query = sqlx::query_as::<_, PosReturnItemRow>(sqlx::AssertSqlSafe(sql));
        for pos_return in &returns {
            query = query.bind(pos_return.id.to_string());
        }
        let item_rows = query.fetch_all(&self.pool).await?;
        let mut items_by_return: std::collections::BTreeMap<Uuid, Vec<PosReturnItem>> =
            std::collections::BTreeMap::new();
        for row in item_rows {
            let item: PosReturnItem = row.try_into()?;
            items_by_return
                .entry(item.pos_return_id)
                .or_default()
                .push(item);
        }

        let result = returns
            .into_iter()
            .map(|pos_return| {
                let items = items_by_return.remove(&pos_return.id).unwrap_or_default();
                (pos_return, items)
            })
            .collect();

        Ok(result)
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosReturn>, AppError> {
        let rows = sqlx::query_as::<_, PosReturnRow>(
            "SELECT id, pos_session_id, store_id, customer_id, pos_invoice_id, reason, total_amount, \
             status, created_at FROM pos_returns ORDER BY created_at DESC, id ASC \
             LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn list_by_session(&self, session_id: Uuid) -> Result<Vec<PosReturn>, AppError> {
        let rows = sqlx::query_as::<_, PosReturnRow>(
            "SELECT id, pos_session_id, store_id, customer_id, pos_invoice_id, reason, total_amount, \
             status, created_at FROM pos_returns WHERE pos_session_id = ? \
             ORDER BY created_at ASC, id ASC",
        )
        .bind(session_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn returned_quantity(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
        product_id: Uuid,
    ) -> Result<BigDecimal, AppError> {
        let total: BigDecimal = sqlx::query_scalar(
            "SELECT CAST(COALESCE(SUM(pri.quantity), 0) AS DECIMAL(15,3)) \
             FROM pos_return_items pri \
             JOIN pos_returns pr ON pr.id = pri.pos_return_id \
             WHERE pr.pos_invoice_id = ? AND pri.product_id = ?",
        )
        .bind(invoice_id.to_string())
        .bind(product_id.to_string())
        .fetch_one(uow.conn())
        .await?;

        Ok(total)
    }

    async fn has_return(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
    ) -> Result<bool, AppError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM pos_returns WHERE pos_invoice_id = ?",
        )
        .bind(invoice_id.to_string())
        .fetch_one(uow.conn())
        .await?;

        Ok(count > 0)
    }

    async fn returned_total(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice_id: Uuid,
    ) -> Result<BigDecimal, AppError> {
        let total: BigDecimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(total_amount), 0) FROM pos_returns WHERE pos_invoice_id = ?",
        )
        .bind(invoice_id.to_string())
        .fetch_one(uow.conn())
        .await?;

        Ok(total)
    }

    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        pos_return: &PosReturn,
        items: &[PosReturnItem],
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO pos_returns (id, pos_session_id, store_id, customer_id, pos_invoice_id, reason, \
             total_amount, status, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(pos_return.id.to_string())
        .bind(pos_return.pos_session_id.to_string())
        .bind(pos_return.store_id.map(|value| value.to_string()))
        .bind(pos_return.customer_id.map(|value| value.to_string()))
        .bind(pos_return.pos_invoice_id.to_string())
        .bind(&pos_return.reason)
        .bind(&pos_return.total_amount)
        .bind(&pos_return.status)
        .bind(ts_to_sql(pos_return.created_at))
        .execute(uow.conn())
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "sesi, customer, atau invoice tidak ditemukan")
        })?;

        for item in items {
            sqlx::query(
                "INSERT INTO pos_return_items (id, pos_return_id, product_id, quantity, \
                 refund_amount) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(item.pos_return_id.to_string())
            .bind(item.product_id.to_string())
            .bind(&item.quantity)
            .bind(&item.refund_amount)
            .execute(uow.conn())
            .await
            .map_err(|err| map_foreign_key_violation(err, "produk tidak ditemukan"))?;
        }

        Ok(())
    }
}
