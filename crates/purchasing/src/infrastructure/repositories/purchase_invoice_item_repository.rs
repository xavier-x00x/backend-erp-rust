//! Implementasi [`PurchaseInvoiceItemRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::purchase_invoice_item::PurchaseInvoiceItem,
    infrastructure::models::PurchaseInvoiceItemRow,
    ports::purchase_invoice_item_repository::PurchaseInvoiceItemRepository,
};
use shared::error::{AppError, map_foreign_key_violation};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository baris tagihan supplier berbasis pool MySQL bersama.
pub struct SqlxPurchaseInvoiceItemRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseInvoiceItemRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseInvoiceItemRepository for SqlxPurchaseInvoiceItemRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseInvoiceItem>, AppError> {
        let row = sqlx::query_as::<_, PurchaseInvoiceItemRow>(
            "SELECT id, purchase_invoice_id, product_id, quantity, unit_price, total_price \
             FROM purchase_invoice_items WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        purchase_invoice_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseInvoiceItem>, AppError> {
        let purchase_invoice_id = purchase_invoice_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, PurchaseInvoiceItemRow>(
            "SELECT id, purchase_invoice_id, product_id, quantity, unit_price, total_price \
             FROM purchase_invoice_items \
             WHERE (? IS NULL OR purchase_invoice_id = ?) \
             ORDER BY id ASC LIMIT ? OFFSET ?",
        )
        .bind(purchase_invoice_id.as_deref())
        .bind(purchase_invoice_id.as_deref())
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, item: &PurchaseInvoiceItem) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO purchase_invoice_items (id, purchase_invoice_id, product_id, quantity, \
             unit_price, total_price) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.purchase_invoice_id.to_string())
        .bind(item.product_id.to_string())
        .bind(&item.quantity)
        .bind(&item.unit_price)
        .bind(&item.total_price)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "tagihan supplier atau produk tidak ditemukan")
        })?;

        Ok(())
    }
}
