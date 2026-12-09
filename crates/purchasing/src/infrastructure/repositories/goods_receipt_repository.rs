//! Implementasi [`GoodsReceiptRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::goods_receipt::GoodsReceipt, infrastructure::models::GoodsReceiptRow,
    ports::goods_receipt_repository::GoodsReceiptRepository,
};
use shared::{
    error::{AppError, map_write_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository penerimaan barang berbasis pool MySQL bersama.
pub struct SqlxGoodsReceiptRepository {
    pool: MySqlPool,
}

impl SqlxGoodsReceiptRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl GoodsReceiptRepository for SqlxGoodsReceiptRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, AppError> {
        let row = sqlx::query_as::<_, GoodsReceiptRow>(
            "SELECT id, purchase_order_id, reference_number, warehouse_id, received_by, status, \
             notes, created_at FROM goods_receipts WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        purchase_order_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<GoodsReceipt>, AppError> {
        let purchase_order_id = purchase_order_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, GoodsReceiptRow>(
            "SELECT id, purchase_order_id, reference_number, warehouse_id, received_by, status, \
             notes, created_at FROM goods_receipts \
             WHERE (? IS NULL OR purchase_order_id = ?) \
             ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(purchase_order_id.as_deref())
        .bind(purchase_order_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, receipt: &GoodsReceipt) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO goods_receipts (id, purchase_order_id, reference_number, warehouse_id, \
             received_by, status, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(receipt.id.to_string())
        .bind(receipt.purchase_order_id.to_string())
        .bind(&receipt.reference_number)
        .bind(receipt.warehouse_id.to_string())
        .bind(receipt.received_by.map(|value| value.to_string()))
        .bind(&receipt.status)
        .bind(&receipt.notes)
        .bind(ts_to_sql(receipt.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor referensi penerimaan sudah dipakai",
                "purchase order, gudang, atau pengguna tidak ditemukan",
            )
        })?;

        Ok(())
    }
}
