//! Implementasi [`GoodsReceiptItemRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::goods_receipt_item::GoodsReceiptItem, infrastructure::models::GoodsReceiptItemRow,
    ports::goods_receipt_item_repository::GoodsReceiptItemRepository,
};
use shared::error::{AppError, map_foreign_key_violation};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository baris penerimaan barang berbasis pool MySQL bersama.
pub struct SqlxGoodsReceiptItemRepository {
    pool: MySqlPool,
}

impl SqlxGoodsReceiptItemRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl GoodsReceiptItemRepository for SqlxGoodsReceiptItemRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<GoodsReceiptItem>, AppError> {
        let row = sqlx::query_as::<_, GoodsReceiptItemRow>(
            "SELECT id, goods_receipt_id, product_id, quantity, unit_price, total_price \
             FROM goods_receipt_items WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        goods_receipt_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<GoodsReceiptItem>, AppError> {
        let goods_receipt_id = goods_receipt_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, GoodsReceiptItemRow>(
            "SELECT id, goods_receipt_id, product_id, quantity, unit_price, total_price \
             FROM goods_receipt_items \
             WHERE (? IS NULL OR goods_receipt_id = ?) \
             ORDER BY id ASC LIMIT ? OFFSET ?",
        )
        .bind(goods_receipt_id.as_deref())
        .bind(goods_receipt_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, item: &GoodsReceiptItem) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO goods_receipt_items (id, goods_receipt_id, product_id, quantity, \
             unit_price, total_price) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.goods_receipt_id.to_string())
        .bind(item.product_id.to_string())
        .bind(item.quantity)
        .bind(&item.unit_price)
        .bind(&item.total_price)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "penerimaan barang atau produk tidak ditemukan")
        })?;

        Ok(())
    }
}
