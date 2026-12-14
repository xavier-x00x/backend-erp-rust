//! Implementasi [`PurchaseInvoiceRepository`] dengan sqlx dan MySQL.
//!
//! Pembayaran berjalan di satu transaksi: tagihan (tabel purchasing) dan jurnal
//! kas lewat command finance.

use crate::{
    domain::purchase_invoice::{PurchaseInvoice, STATUS_PAID, STATUS_PENDING},
    infrastructure::models::PurchaseInvoiceRow,
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository,
};
use jiff::Timestamp;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Kode akun utang usaha dan kas dari `0004_seed_core.sql`.
const PAYABLE_ACCOUNT_CODE: &str = "2-1000";
const CASH_ACCOUNT_CODE: &str = "1-1000";

/// Repository tagihan supplier berbasis pool MySQL bersama.
pub struct SqlxPurchaseInvoiceRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseInvoiceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseInvoiceRepository for SqlxPurchaseInvoiceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseInvoice>, AppError> {
        let row = sqlx::query_as::<_, PurchaseInvoiceRow>(
            "SELECT id, purchase_order_id, supplier_id, invoice_number, issue_date, due_date, \
             status, total_amount, tax_amount, paid_amount, notes, created_by, paid_at, \
             created_at, updated_at FROM purchase_invoices WHERE id = ?",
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
    ) -> Result<Vec<PurchaseInvoice>, AppError> {
        let purchase_order_id = purchase_order_id.map(|id| id.to_string());

        let rows = sqlx::query_as::<_, PurchaseInvoiceRow>(
            "SELECT id, purchase_order_id, supplier_id, invoice_number, issue_date, due_date, \
             status, total_amount, tax_amount, paid_amount, notes, created_by, paid_at, \
             created_at, updated_at \
             FROM purchase_invoices \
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

    async fn create(&self, invoice: &PurchaseInvoice) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO purchase_invoices (id, purchase_order_id, supplier_id, invoice_number, \
             issue_date, due_date, status, total_amount, tax_amount, notes, created_by, \
             created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(invoice.id.to_string())
        .bind(invoice.purchase_order_id.map(|value| value.to_string()))
        .bind(invoice.supplier_id.to_string())
        .bind(&invoice.invoice_number)
        .bind(date_to_sql(invoice.issue_date))
        .bind(invoice.due_date.map(date_to_sql))
        .bind(&invoice.status)
        .bind(&invoice.total_amount)
        .bind(&invoice.tax_amount)
        .bind(&invoice.notes)
        .bind(invoice.created_by.map(|value| value.to_string()))
        .bind(ts_to_sql(invoice.created_at))
        .bind(ts_to_sql(invoice.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor invoice sudah dipakai",
                "purchase order, supplier, atau pengguna tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn pay(
        &self,
        invoice: &PurchaseInvoice,
        amount: &bigdecimal::BigDecimal,
        settled_ids: &[Uuid],
    ) -> Result<(), AppError> {
        let paid_at = invoice
            .paid_at
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("waktu bayar belum diisi")))?;

        let mut uow = UnitOfWork::begin(&self.pool).await?;

        let result = sqlx::query(
            "UPDATE purchase_invoices SET status = ?, paid_amount = ?, paid_at = ?, updated_at = ? \
             WHERE id = ? AND status = ?",
        )
        .bind(&invoice.status)
        .bind(&invoice.paid_amount)
        .bind(ts_to_sql(paid_at))
        .bind(ts_to_sql(paid_at))
        .bind(invoice.id.to_string())
        .bind(STATUS_PENDING)
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict("tagihan sudah dibayar"));
        }

        for id in settled_ids {
            sqlx::query(
                "UPDATE sales_item_promotions \
                 SET settled_at = ?, settled_purchase_invoice_id = ? \
                 WHERE id = ?",
            )
            .bind(ts_to_sql(paid_at))
            .bind(invoice.id.to_string())
            .bind(id.to_string())
            .execute(uow.conn())
            .await?;
        }

        if amount > &bigdecimal::BigDecimal::from(0) {
            let journal = SqlxJournalPostingRepository::new();
            PostJournalEntryHandler::new(&journal)
                .handle(&mut uow, journal_command(invoice, amount, paid_at)?)
                .await?;
        }

        uow.commit().await
    }

    async fn unsettled_supplier_promotion_burdens(
        &self,
        supplier_id: Uuid,
    ) -> Result<Vec<(Uuid, bigdecimal::BigDecimal)>, AppError> {
        let rows: Vec<(String, bigdecimal::BigDecimal)> = sqlx::query_as(
            "SELECT sip.id, sip.supplier_burden \
             FROM sales_item_promotions sip \
             JOIN promotions p ON p.id = sip.promotion_id \
             WHERE p.sponsor_supplier_id = ? AND sip.settled_at IS NULL \
             ORDER BY sip.id ASC",
        )
        .bind(supplier_id.to_string())
        .fetch_all(&self.pool)
        .await?;
        let mut result = Vec::with_capacity(rows.len());
        for (id, burden) in rows {
            let uuid = Uuid::parse_str(&id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id beban promo tidak valid")))?;
            result.push((uuid, burden));
        }
        Ok(result)
    }

    async fn allocate(
        &self,
        allocations: &[(PurchaseInvoice, bigdecimal::BigDecimal)],
    ) -> Result<(), AppError> {
        if allocations.is_empty() {
            return Err(AppError::validation("alokasi pembayaran kosong"));
        }

        let mut uow = UnitOfWork::begin(&self.pool).await?;

        for (invoice, _) in allocations {
            let paid_at = invoice
                .paid_at
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("waktu bayar belum diisi")))?;

            let result = sqlx::query(
                "UPDATE purchase_invoices SET status = ?, paid_amount = ?, paid_at = ?, updated_at = ? \
                 WHERE id = ? AND status = 'pending'",
            )
            .bind(&invoice.status)
            .bind(&invoice.paid_amount)
            .bind(ts_to_sql(paid_at))
            .bind(ts_to_sql(paid_at))
            .bind(invoice.id.to_string())
            .execute(uow.conn())
            .await?;

            if result.rows_affected() == 0 {
                return Err(AppError::conflict("tagihan sudah dibayar"));
            }
        }

        let total: bigdecimal::BigDecimal =
            allocations.iter().map(|(_, amount)| amount.clone()).sum();
        let paid_at = allocations[0].0.paid_at.expect("paid_at sudah diisi");
        let entry_date = paid_at
            .in_tz("UTC")
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?
            .date();
        let zero = bigdecimal::BigDecimal::from(0);

        let journal = SqlxJournalPostingRepository::new();
        PostJournalEntryHandler::new(&journal)
            .handle(
                &mut uow,
                PostJournalEntryCommand {
                    reference_number: format!("ALLOC-{}", uuid::Uuid::now_v7()),
                    description: Some("Alokasi pembayaran supplier".to_string()),
                    entry_date,
                    notes: None,
                    created_by: None,
                    lines: vec![
                        JournalPostingLine {
                            account_code: PAYABLE_ACCOUNT_CODE.to_string(),
                            debit: total.clone(),
                            credit: zero.clone(),
                            description: Some("Alokasi pembayaran supplier".to_string()),
                        },
                        JournalPostingLine {
                            account_code: CASH_ACCOUNT_CODE.to_string(),
                            debit: zero,
                            credit: total,
                            description: Some("Alokasi pembayaran supplier".to_string()),
                        },
                    ],
                },
            )
            .await?;

        uow.commit().await
    }

    async fn aging(
        &self,
        as_of: jiff::civil::Date,
    ) -> Result<Vec<(String, bigdecimal::BigDecimal)>, AppError> {
        let as_of_sql = date_to_sql(as_of);

        let rows = sqlx::query_as::<_, (String, bigdecimal::BigDecimal)>(
            "SELECT CASE WHEN due_date IS NULL OR due_date >= ? THEN 'current' \
             WHEN DATEDIFF(?, due_date) <= 30 THEN '1-30' \
             WHEN DATEDIFF(?, due_date) <= 60 THEN '31-60' \
             WHEN DATEDIFF(?, due_date) <= 90 THEN '61-90' \
             ELSE '90+' END AS bucket, \
             COALESCE(SUM(total_amount - paid_amount), 0) AS total \
             FROM purchase_invoices \
             WHERE status <> 'paid' \
             GROUP BY bucket",
        )
        .bind(as_of_sql)
        .bind(as_of_sql)
        .bind(as_of_sql)
        .bind(as_of_sql)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    async fn ensure_three_way_match(&self, invoice: &PurchaseInvoice) -> Result<(), AppError> {
        let po_id = match invoice.purchase_order_id {
            Some(id) => id,
            None => return Ok(()),
        };

        let po_rows = sqlx::query_as::<_, (String, bigdecimal::BigDecimal, bigdecimal::BigDecimal)>(
            "SELECT product_id, quantity, unit_price FROM purchase_order_items WHERE purchase_order_id = ?",
        )
        .bind(po_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let gr_rows = sqlx::query_as::<_, (String, bigdecimal::BigDecimal)>(
            "SELECT gri.product_id, gri.quantity \
             FROM goods_receipt_items gri \
             JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
             WHERE gr.purchase_order_id = ? AND gr.status = 'received'",
        )
        .bind(po_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let pi_rows = sqlx::query_as::<_, (String, bigdecimal::BigDecimal, bigdecimal::BigDecimal)>(
            "SELECT product_id, quantity, unit_price FROM purchase_invoice_items WHERE purchase_invoice_id = ?",
        )
        .bind(invoice.id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let all_pi_rows = sqlx::query_as::<_, (String, bigdecimal::BigDecimal)>(
            "SELECT pii.product_id, pii.quantity \
             FROM purchase_invoice_items pii \
             JOIN purchase_invoices pi ON pi.id = pii.purchase_invoice_id \
             WHERE pi.purchase_order_id = ?",
        )
        .bind(po_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        use std::collections::BTreeMap;
        let mut ordered: BTreeMap<String, (bigdecimal::BigDecimal, bigdecimal::BigDecimal)> =
            BTreeMap::new();
        for (product_id, quantity, unit_price) in po_rows {
            let entry = ordered
                .entry(product_id)
                .or_insert_with(|| (bigdecimal::BigDecimal::from(0), unit_price.clone()));
            entry.0 += quantity;
        }

        let mut received: BTreeMap<String, bigdecimal::BigDecimal> = BTreeMap::new();
        for (product_id, quantity) in gr_rows {
            *received
                .entry(product_id)
                .or_insert_with(|| bigdecimal::BigDecimal::from(0)) += quantity;
        }

        for (product_id, received_qty) in &received {
            let (ordered_qty, _) = ordered
                .get(product_id)
                .ok_or_else(|| AppError::validation("produk penerimaan tidak ada di pesanan"))?;
            if received_qty > ordered_qty {
                return Err(AppError::validation("jumlah penerimaan melebihi pesanan"));
            }
        }

        let mut billed: BTreeMap<String, bigdecimal::BigDecimal> = BTreeMap::new();
        for (product_id, quantity) in all_pi_rows {
            *billed
                .entry(product_id)
                .or_insert_with(|| bigdecimal::BigDecimal::from(0)) += quantity;
        }
        for (product_id, billed_qty) in &billed {
            let (ordered_qty, _) = ordered
                .get(product_id)
                .ok_or_else(|| AppError::validation("produk tagihan tidak ada di pesanan"))?;
            if billed_qty > ordered_qty {
                return Err(AppError::validation("jumlah tagihan melebihi pesanan"));
            }
            let received_qty = received
                .get(product_id)
                .cloned()
                .unwrap_or_else(|| bigdecimal::BigDecimal::from(0));
            if *billed_qty > received_qty {
                return Err(AppError::validation("jumlah tagihan melebihi penerimaan"));
            }
        }

        for (product_id, _, billed_price) in &pi_rows {
            if let Some((_, ordered_price)) = ordered.get(product_id)
                && billed_price != ordered_price
            {
                return Err(AppError::validation(
                    "harga satuan tagihan tidak cocok dengan pesanan",
                ));
            }
        }

        Ok(())
    }
}

/// Jurnal kas: debit Utang Usaha, kredit Kas.
fn journal_command(
    invoice: &PurchaseInvoice,
    amount: &bigdecimal::BigDecimal,
    paid_at: Timestamp,
) -> Result<PostJournalEntryCommand, AppError> {
    let description = format!("Pembayaran tagihan {}", invoice.invoice_number);
    let entry_date = paid_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?
        .date();
    let zero = bigdecimal::BigDecimal::from(0);

    // Pembayaran penuh memakai nomor invoice sebagai referensi jurnal.
    // Pembayaran sebagian memakai referensi unik agar tidak bentrok.
    let reference_number = if invoice.status == STATUS_PAID {
        invoice.invoice_number.clone()
    } else {
        format!("{}-{}", invoice.invoice_number, uuid::Uuid::now_v7())
    };

    Ok(PostJournalEntryCommand {
        reference_number,
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: None,
        lines: vec![
            JournalPostingLine {
                account_code: PAYABLE_ACCOUNT_CODE.to_string(),
                debit: amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: CASH_ACCOUNT_CODE.to_string(),
                debit: zero,
                credit: amount.clone(),
                description: Some(description),
            },
        ],
    })
}
