//! Implementasi [`GoodsReceiptRepository`] dengan sqlx dan MySQL.
//!
//! Posting berjalan di satu transaksi: status penerimaan (tabel purchasing),
//! stok lewat command inventory, dan jurnal lewat command finance.

use crate::{
    domain::{
        goods_receipt::{GoodsReceipt, STATUS_PENDING},
        goods_receipt_item::GoodsReceiptItem,
    },
    infrastructure::models::GoodsReceiptRow,
    ports::goods_receipt_repository::GoodsReceiptRepository,
};
use bigdecimal::BigDecimal;
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository,
};
use inventory::{
    cqrs::commands::add_stock::{AddStockCommand, AddStockHandler},
    infrastructure::repositories::stock_repository::SqlxStockRepository,
};
use jiff::Timestamp;
use shared::{
    error::{AppError, map_foreign_key_violation, map_write_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Kode akun persediaan dan utang usaha dari `0004_seed_core.sql`.
const INVENTORY_ACCOUNT_CODE: &str = "1-1300";
const PAYABLE_ACCOUNT_CODE: &str = "2-1000";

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
            "SELECT id, purchase_order_id, supplier_id, reference_number, warehouse_id, \
             received_by, status, is_over_received_override, override_approved_by_id, notes, \
             received_at, created_at \
             FROM goods_receipts WHERE id = ?",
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
            "SELECT id, purchase_order_id, supplier_id, reference_number, warehouse_id, \
             received_by, status, is_over_received_override, override_approved_by_id, notes, \
             received_at, created_at \
             FROM goods_receipts \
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
        if let Some(po_id) = receipt.purchase_order_id {
            let po_status: Option<String> =
                sqlx::query_scalar("SELECT status FROM purchase_orders WHERE id = ?")
                    .bind(po_id.to_string())
                    .fetch_optional(&self.pool)
                    .await?;
            match po_status.as_deref() {
                Some("approved") | Some("partially_received") => {}
                _ => return Err(AppError::validation("pesanan pembelian belum disetujui")),
            }
        }

        sqlx::query(
            "INSERT INTO goods_receipts (id, purchase_order_id, supplier_id, reference_number, \
             warehouse_id, received_by, status, is_over_received_override, override_approved_by_id, \
             notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(receipt.id.to_string())
        .bind(receipt.purchase_order_id.map(|value| value.to_string()))
        .bind(receipt.supplier_id.map(|value| value.to_string()))
        .bind(&receipt.reference_number)
        .bind(receipt.warehouse_id.to_string())
        .bind(receipt.received_by.map(|value| value.to_string()))
        .bind(&receipt.status)
        .bind(receipt.is_over_received_override)
        .bind(receipt.override_approved_by.map(|value| value.to_string()))
        .bind(&receipt.notes)
        .bind(shared::time_conv::ts_to_sql(receipt.created_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            shared::error::map_write_violation(
                err,
                "nomor referensi penerimaan sudah dipakai",
                "purchase order, supplier, gudang, atau pengguna tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn create_with_items(
        &self,
        uow: &mut UnitOfWork<'_>,
        receipt: &GoodsReceipt,
        items: &[GoodsReceiptItem],
    ) -> Result<(), AppError> {
        insert_receipt(uow, receipt).await?;

        for item in items {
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
            .execute(uow.conn())
            .await
            .map_err(|err| {
                map_write_violation(
                    err,
                    "nomor referensi penerimaan sudah dipakai",
                    "baris PO atau produk tidak ditemukan",
                )
            })?;
        }

        Ok(())
    }

    async fn approve_over_receive(
        &self,
        id: Uuid,
        approver_id: Uuid,
    ) -> Result<GoodsReceipt, AppError> {
        // Hanya penerimaan yang belum diposting yang bisa disetujui, supaya
        // izin tidak berlaku surut pada penerimaan yang sudah masuk stok.
        let result = sqlx::query(
            "UPDATE goods_receipts SET is_over_received_override = TRUE, \
             override_approved_by_id = ? WHERE id = ? AND status = ?",
        )
        .bind(approver_id.to_string())
        .bind(id.to_string())
        .bind(STATUS_PENDING)
        .execute(&self.pool)
        .await
        .map_err(|err| map_foreign_key_violation(err, "pengguna tidak ditemukan"))?;

        if result.rows_affected() == 0 {
            let status: Option<String> =
                sqlx::query_scalar("SELECT status FROM goods_receipts WHERE id = ?")
                    .bind(id.to_string())
                    .fetch_optional(&self.pool)
                    .await?;

            return match status {
                Some(_) => Err(AppError::conflict("penerimaan sudah diposting")),
                None => Err(AppError::not_found("penerimaan barang tidak ditemukan")),
            };
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("penerimaan barang tidak ditemukan"))
    }

    async fn post(
        &self,
        uow: &mut UnitOfWork<'_>,
        receipt: &GoodsReceipt,
        items: &[GoodsReceiptItem],
    ) -> Result<(), AppError> {
        if let Some(po_id) = receipt.purchase_order_id {
            let po_status: Option<String> =
                sqlx::query_scalar("SELECT status FROM purchase_orders WHERE id = ?")
                    .bind(po_id.to_string())
                    .fetch_optional(uow.conn())
                    .await?;
            match po_status.as_deref() {
                Some("approved") | Some("partially_received") => {}
                _ => return Err(AppError::validation("pesanan pembelian belum disetujui")),
            }
        }

        let received_at = receipt
            .received_at
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("waktu terima belum diisi")))?;

        mark_received(uow, receipt, received_at).await?;

        if let Some(po_id) = receipt.purchase_order_id {
            update_po_status(uow, po_id).await?;
        }

        let stock = SqlxStockRepository::new();
        for item in items {
            let received = item.received_quantity();
            let units = crate::stock_units::to_stock_units(&received)?;
            if units > 0 {
                AddStockHandler::new(&stock)
                    .handle(
                        uow,
                        AddStockCommand {
                            product_id: item.product_id,
                            quantity: units,
                        },
                    )
                    .await?;
            }
        }

        let journal = SqlxJournalPostingRepository::new();
        PostJournalEntryHandler::new(&journal)
            .handle(uow, journal_command(receipt, items, received_at)?)
            .await?;

        Ok(())
    }
}

/// Tulis satu baris penerimaan. PO hanya diperiksa bila penerimaan memakai PO.
async fn insert_receipt(uow: &mut UnitOfWork<'_>, receipt: &GoodsReceipt) -> Result<(), AppError> {
    if let Some(po_id) = receipt.purchase_order_id {
        let po_status: Option<String> =
            sqlx::query_scalar("SELECT status FROM purchase_orders WHERE id = ?")
                .bind(po_id.to_string())
                .fetch_optional(uow.conn())
                .await?;
        match po_status.as_deref() {
            Some("approved") | Some("partially_received") => {}
            _ => return Err(AppError::validation("pesanan pembelian belum disetujui")),
        }
    }

    sqlx::query(
        "INSERT INTO goods_receipts (id, purchase_order_id, supplier_id, reference_number, \
         warehouse_id, received_by, status, is_over_received_override, override_approved_by_id, \
         notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(receipt.id.to_string())
    .bind(receipt.purchase_order_id.map(|value| value.to_string()))
    .bind(receipt.supplier_id.map(|value| value.to_string()))
    .bind(&receipt.reference_number)
    .bind(receipt.warehouse_id.to_string())
    .bind(receipt.received_by.map(|value| value.to_string()))
    .bind(&receipt.status)
    .bind(receipt.is_over_received_override)
    .bind(receipt.override_approved_by.map(|value| value.to_string()))
    .bind(&receipt.notes)
    .bind(ts_to_sql(receipt.created_at))
    .execute(uow.conn())
    .await
    .map_err(|err| {
        map_write_violation(
            err,
            "nomor referensi penerimaan sudah dipakai",
            "purchase order, supplier, gudang, atau pengguna tidak ditemukan",
        )
    })?;

    Ok(())
}

/// Ubah status hanya bila masih `pending`, agar dua request tidak memposting dua kali.
async fn mark_received(
    uow: &mut UnitOfWork<'_>,
    receipt: &GoodsReceipt,
    received_at: Timestamp,
) -> Result<(), AppError> {
    let result = sqlx::query(
        "UPDATE goods_receipts SET status = ?, received_at = ? WHERE id = ? AND status = ?",
    )
    .bind(&receipt.status)
    .bind(ts_to_sql(received_at))
    .bind(receipt.id.to_string())
    .bind(STATUS_PENDING)
    .execute(uow.conn())
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::conflict("penerimaan sudah diposting"));
    }

    Ok(())
}

/// Perbarui status PO berdasarkan jumlah yang sudah diterima.
async fn update_po_status(uow: &mut UnitOfWork<'_>, po_id: Uuid) -> Result<(), AppError> {
    let ordered: Vec<(String, BigDecimal)> = sqlx::query_as(
        "SELECT product_id, CAST(COALESCE(SUM(quantity), 0) AS DECIMAL(15,3)) \
         FROM purchase_order_items WHERE purchase_order_id = ? GROUP BY product_id",
    )
    .bind(po_id.to_string())
    .fetch_all(uow.conn())
    .await?;

    // Barang ditolak tidak dihitung sebagai diterima.
    let received_rows: Vec<(String, BigDecimal)> = sqlx::query_as(
        "SELECT gri.product_id, \
         CAST(COALESCE(SUM(gri.quantity - gri.rejected_quantity), 0) AS DECIMAL(15,3)) \
         FROM goods_receipt_items gri \
         JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
         WHERE gr.purchase_order_id = ? AND gr.status = 'received' \
         GROUP BY gri.product_id",
    )
    .bind(po_id.to_string())
    .fetch_all(uow.conn())
    .await?;

    let mut received_map = std::collections::HashMap::new();
    for (product_id, qty) in received_rows {
        received_map.insert(product_id, qty);
    }

    let mut any_received = false;
    let mut all_received = !ordered.is_empty();
    for (product_id, qty_ordered) in &ordered {
        let received = received_map
            .get(product_id)
            .cloned()
            .unwrap_or_else(|| BigDecimal::from(0));
        if received > 0 {
            any_received = true;
        }
        if received < *qty_ordered {
            all_received = false;
        }
    }

    let new_status = if ordered.is_empty() {
        "approved"
    } else if all_received {
        "received"
    } else if any_received {
        "partially_received"
    } else {
        "approved"
    };

    sqlx::query(
        "UPDATE purchase_orders SET status = ? \
         WHERE id = ? AND status IN ('approved', 'partially_received')",
    )
    .bind(new_status)
    .bind(po_id.to_string())
    .execute(uow.conn())
    .await?;

    Ok(())
}

/// Jurnal persediaan: debit Persediaan, kredit Utang Usaha.
fn journal_command(
    receipt: &GoodsReceipt,
    items: &[GoodsReceiptItem],
    received_at: Timestamp,
) -> Result<PostJournalEntryCommand, AppError> {
    let total: BigDecimal = items
        .iter()
        .map(|item| item.unit_price.clone() * item.received_quantity())
        .sum();
    let description = format!("Penerimaan barang {}", receipt.reference_number);
    let entry_date = received_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();

    Ok(PostJournalEntryCommand {
        reference_number: receipt.reference_number.clone(),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: receipt.received_by,
        lines: vec![
            JournalPostingLine {
                account_code: INVENTORY_ACCOUNT_CODE.to_string(),
                debit: total.clone(),
                credit: BigDecimal::from(0),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: PAYABLE_ACCOUNT_CODE.to_string(),
                debit: BigDecimal::from(0),
                credit: total,
                description: Some(description),
            },
        ],
    })
}
