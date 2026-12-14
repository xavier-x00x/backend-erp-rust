//! Implementasi [`PurchaseOrderItemRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::purchase_order_item::PurchaseOrderItem, infrastructure::models::PurchaseOrderItemRow,
    ports::purchase_order_item_repository::PurchaseOrderItemRepository,
};
use shared::error::{AppError, map_foreign_key_violation};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository baris pesanan pembelian berbasis pool MySQL bersama.
pub struct SqlxPurchaseOrderItemRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseOrderItemRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseOrderItemRepository for SqlxPurchaseOrderItemRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrderItem>, AppError> {
        let row = sqlx::query_as::<_, PurchaseOrderItemRow>(
            "SELECT poi.id, poi.purchase_order_id, poi.product_id, poi.quantity, poi.unit_price, \
             poi.discount_percent, poi.tax_rate, poi.total_price, \
                           CAST(COALESCE((SELECT SUM(gri.quantity - gri.rejected_quantity) FROM goods_receipt_items gri \
              JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
              WHERE gr.purchase_order_id = poi.purchase_order_id AND gri.product_id = poi.product_id \
              AND gr.status = 'received'), 0) AS DECIMAL(15,3)) AS received_quantity \
             FROM purchase_order_items poi WHERE poi.id = ?",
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
    ) -> Result<Vec<PurchaseOrderItem>, AppError> {
        let purchase_order_id = purchase_order_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, PurchaseOrderItemRow>(
            "SELECT poi.id, poi.purchase_order_id, poi.product_id, poi.quantity, poi.unit_price, \
             poi.discount_percent, poi.tax_rate, poi.total_price, \
                           CAST(COALESCE((SELECT SUM(gri.quantity - gri.rejected_quantity) FROM goods_receipt_items gri \
              JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
              WHERE gr.purchase_order_id = poi.purchase_order_id AND gri.product_id = poi.product_id \
              AND gr.status = 'received'), 0) AS DECIMAL(15,3)) AS received_quantity \
             FROM purchase_order_items poi \
             WHERE (? IS NULL OR poi.purchase_order_id = ?) \
             ORDER BY poi.id ASC LIMIT ? OFFSET ?",
        )
        .bind(purchase_order_id.as_deref())
        .bind(purchase_order_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, item: &PurchaseOrderItem) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO purchase_order_items (id, purchase_order_id, product_id, quantity, \
             unit_price, discount_percent, tax_rate, total_price) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.purchase_order_id.to_string())
        .bind(item.product_id.to_string())
        .bind(&item.quantity)
        .bind(&item.unit_price)
        .bind(&item.discount_percent)
        .bind(&item.tax_rate)
        .bind(&item.total_price)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "purchase order atau produk tidak ditemukan")
        })?;

        Ok(())
    }
}
