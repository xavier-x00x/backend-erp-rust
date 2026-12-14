//! Implementasi [`GoodsReceiptItemRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::goods_receipt_item::GoodsReceiptItem, infrastructure::models::GoodsReceiptItemRow,
    ports::goods_receipt_item_repository::GoodsReceiptItemRepository,
};
use bigdecimal::BigDecimal;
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
            "SELECT id, goods_receipt_id, purchase_order_item_id, product_id, quantity, \
             rejected_quantity, unit_price, total_price, reject_reason \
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
            "SELECT id, goods_receipt_id, purchase_order_item_id, product_id, quantity, \
             rejected_quantity, unit_price, total_price, reject_reason \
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
            "INSERT INTO goods_receipt_items (id, goods_receipt_id, purchase_order_item_id, \
             product_id, quantity, rejected_quantity, unit_price, total_price, reject_reason) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.goods_receipt_id.to_string())
        .bind(item.purchase_order_item_id.map(|value| value.to_string()))
        .bind(item.product_id.to_string())
        .bind(&item.quantity)
        .bind(&item.rejected_quantity)
        .bind(&item.unit_price)
        .bind(&item.total_price)
        .bind(&item.reject_reason)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(
                err,
                "penerimaan barang, baris PO, atau produk tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn ensure_within_order(
        &self,
        goods_receipt_id: Uuid,
        purchase_order_item_id: Option<Uuid>,
        product_id: Uuid,
        quantity: BigDecimal,
        rejected_quantity: BigDecimal,
    ) -> Result<(), AppError> {
        let receipt: Option<(Option<String>, bool)> = sqlx::query_as(
            "SELECT purchase_order_id, is_over_received_override FROM goods_receipts WHERE id = ?",
        )
        .bind(goods_receipt_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        // Penerimaan langsung (tanpa PO) tidak dibatasi pesanan.
        let Some((Some(po_id), override_approved)) = receipt else {
            return Ok(());
        };

        let po_status: Option<String> =
            sqlx::query_scalar("SELECT status FROM purchase_orders WHERE id = ?")
                .bind(&po_id)
                .fetch_optional(&self.pool)
                .await?;
        if !matches!(
            po_status.as_deref(),
            Some("approved") | Some("partially_received")
        ) {
            return Err(AppError::validation("pesanan pembelian belum disetujui"));
        }

        // Jumlah yang dihitung terhadap pesanan adalah yang diterima (baik),
        // bukan yang ditolak.
        let received_now = &quantity - &rejected_quantity;
        if received_now < 0 {
            return Err(AppError::validation(
                "jumlah ditolak melebihi jumlah diterima",
            ));
        }

        // Penerimaan yang sudah disetujui lewat PIN tidak dibatasi pesanan.
        if override_approved {
            return Ok(());
        }

        // Jika baris PO dirujuk, validasi terhadap baris itu; kalau tidak,
        // gunakan agregasi per produk (perilaku lama).
        if let Some(po_item_id) = purchase_order_item_id {
            let ordered: BigDecimal = sqlx::query_scalar(
                "SELECT CAST(COALESCE(quantity, 0) AS DECIMAL(15,3)) FROM purchase_order_items \
                 WHERE id = ?",
            )
            .bind(po_item_id.to_string())
            .fetch_optional(&self.pool)
            .await?
            .unwrap_or_else(|| BigDecimal::from(0));

            if ordered <= 0 {
                return Ok(());
            }

            let received: BigDecimal = sqlx::query_scalar(
                "SELECT CAST(COALESCE(SUM(gri.quantity - gri.rejected_quantity), 0) \
                 AS DECIMAL(15,3)) \
                 FROM goods_receipt_items gri \
                 JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
                 WHERE gr.purchase_order_id = ? AND gri.purchase_order_item_id = ?",
            )
            .bind(&po_id)
            .bind(po_item_id.to_string())
            .fetch_one(&self.pool)
            .await?;

            if received + received_now > ordered {
                return Err(AppError::validation("jumlah penerimaan melebihi pesanan"));
            }
            return Ok(());
        }

        let ordered: BigDecimal = sqlx::query_scalar(
            "SELECT CAST(COALESCE(SUM(quantity), 0) AS DECIMAL(15,3)) FROM purchase_order_items \
             WHERE purchase_order_id = ? AND product_id = ?",
        )
        .bind(&po_id)
        .bind(product_id.to_string())
        .fetch_one(&self.pool)
        .await?;

        if ordered <= 0 {
            return Ok(());
        }

        let received: BigDecimal = sqlx::query_scalar(
            "SELECT CAST(COALESCE(SUM(gri.quantity - gri.rejected_quantity), 0) \
             AS DECIMAL(15,3)) \
             FROM goods_receipt_items gri \
             JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
             WHERE gr.purchase_order_id = ? AND gri.product_id = ?",
        )
        .bind(&po_id)
        .bind(product_id.to_string())
        .fetch_one(&self.pool)
        .await?;

        if received + received_now > ordered {
            return Err(AppError::validation("jumlah penerimaan melebihi pesanan"));
        }

        Ok(())
    }
}
