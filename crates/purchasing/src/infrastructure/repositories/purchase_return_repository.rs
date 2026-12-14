//! Implementasi [`PurchaseReturnRepository`] dengan sqlx dan MySQL.
//!
//! Posting berjalan di satu transaksi: status retur, pengurangan stok lewat
//! command inventory, dan jurnal pembalik lewat command finance.

use crate::{
    domain::purchase_return::{PurchaseReturn, PurchaseReturnItem, STATUS_DRAFT},
    infrastructure::models::{PurchaseReturnItemRow, PurchaseReturnRow},
    ports::purchase_return_repository::PurchaseReturnRepository,
};
use bigdecimal::BigDecimal;
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    infrastructure::repositories::journal_posting_repository::SqlxJournalPostingRepository,
};
use inventory::{
    cqrs::commands::reduce_stock::{ReduceStockCommand, ReduceStockHandler},
    infrastructure::repositories::stock_repository::SqlxStockRepository,
};
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Kode akun utang usaha dan persediaan dari `0004_seed_core.sql`.
const PAYABLE_ACCOUNT_CODE: &str = "2-1000";
const INVENTORY_ACCOUNT_CODE: &str = "1-1300";

/// Repository retur pembelian berbasis pool MySQL bersama.
pub struct SqlxPurchaseReturnRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseReturnRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseReturnRepository for SqlxPurchaseReturnRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseReturn>, AppError> {
        let row = sqlx::query_as::<_, PurchaseReturnRow>(
            "SELECT id, return_number, return_date, purchase_invoice_id, supplier_id, status, \
             subtotal, tax_amount, total_amount, notes, created_by, posted_by, posted_at, \
             created_at, updated_at FROM purchase_returns WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PurchaseReturn>, AppError> {
        let rows = sqlx::query_as::<_, PurchaseReturnRow>(
            "SELECT id, return_number, return_date, purchase_invoice_id, supplier_id, status, \
             subtotal, tax_amount, total_amount, notes, created_by, posted_by, posted_at, \
             created_at, updated_at FROM purchase_returns \
             ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn list_items(
        &self,
        purchase_return_id: Uuid,
    ) -> Result<Vec<PurchaseReturnItem>, AppError> {
        let rows = sqlx::query_as::<_, PurchaseReturnItemRow>(
            "SELECT id, purchase_return_id, product_id, quantity, unit_price, total_price \
             FROM purchase_return_items WHERE purchase_return_id = ? ORDER BY id ASC",
        )
        .bind(purchase_return_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(
        &self,
        purchase_return: &PurchaseReturn,
        items: &[PurchaseReturnItem],
    ) -> Result<(), AppError> {
        let mut uow = UnitOfWork::begin(&self.pool).await?;

        sqlx::query(
            "INSERT INTO purchase_returns (id, return_number, return_date, purchase_invoice_id, \
             supplier_id, status, subtotal, tax_amount, total_amount, notes, created_by, \
             created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(purchase_return.id.to_string())
        .bind(&purchase_return.return_number)
        .bind(date_to_sql(purchase_return.return_date))
        .bind(purchase_return.purchase_invoice_id.to_string())
        .bind(purchase_return.supplier_id.to_string())
        .bind(&purchase_return.status)
        .bind(&purchase_return.subtotal)
        .bind(&purchase_return.tax_amount)
        .bind(&purchase_return.total_amount)
        .bind(&purchase_return.notes)
        .bind(purchase_return.created_by.map(|value| value.to_string()))
        .bind(ts_to_sql(purchase_return.created_at))
        .bind(ts_to_sql(purchase_return.updated_at))
        .execute(uow.conn())
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor retur sudah dipakai",
                "tagihan, supplier, atau pengguna tidak ditemukan",
            )
        })?;

        for item in items {
            sqlx::query(
                "INSERT INTO purchase_return_items (id, purchase_return_id, product_id, quantity, \
                 unit_price, total_price) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(purchase_return.id.to_string())
            .bind(item.product_id.to_string())
            .bind(&item.quantity)
            .bind(&item.unit_price)
            .bind(&item.total_price)
            .execute(uow.conn())
            .await
            .map_err(|err| {
                map_write_violation(err, "baris retur ganda", "produk tidak ditemukan")
            })?;
        }

        uow.commit().await
    }

    async fn post(
        &self,
        purchase_return: &PurchaseReturn,
        items: &[PurchaseReturnItem],
    ) -> Result<(), AppError> {
        let posted_at = purchase_return
            .posted_at
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("waktu posting belum diisi")))?;

        let mut uow = UnitOfWork::begin(&self.pool).await?;

        let result = sqlx::query(
            "UPDATE purchase_returns SET status = ?, posted_by = ?, posted_at = ?, updated_at = ? \
             WHERE id = ? AND status = ?",
        )
        .bind(&purchase_return.status)
        .bind(purchase_return.posted_by.map(|value| value.to_string()))
        .bind(ts_to_sql(posted_at))
        .bind(ts_to_sql(posted_at))
        .bind(purchase_return.id.to_string())
        .bind(STATUS_DRAFT)
        .execute(uow.conn())
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict("retur sudah diposting"));
        }

        let stock = SqlxStockRepository::new();
        for item in items {
            let units = crate::stock_units::to_stock_units(&item.quantity)?;
            if units > 0 {
                ReduceStockHandler::new(&stock)
                    .handle(
                        &mut uow,
                        ReduceStockCommand {
                            product_id: item.product_id,
                            quantity: units,
                        },
                    )
                    .await?;
            }
        }

        let journal = SqlxJournalPostingRepository::new();
        PostJournalEntryHandler::new(&journal)
            .handle(&mut uow, journal_command(purchase_return, posted_at)?)
            .await?;

        uow.commit().await
    }
}

/// Jurnal pembalik retur: debit Utang Usaha, kredit Persediaan.
fn journal_command(
    purchase_return: &PurchaseReturn,
    posted_at: jiff::Timestamp,
) -> Result<PostJournalEntryCommand, AppError> {
    let description = format!("Retur pembelian {}", purchase_return.return_number);
    let entry_date = posted_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();
    let zero = BigDecimal::from(0);

    Ok(PostJournalEntryCommand {
        reference_number: purchase_return.return_number.clone(),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: purchase_return.posted_by,
        lines: vec![
            JournalPostingLine {
                account_code: PAYABLE_ACCOUNT_CODE.to_string(),
                debit: purchase_return.total_amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: INVENTORY_ACCOUNT_CODE.to_string(),
                debit: zero,
                credit: purchase_return.total_amount.clone(),
                description: Some(description),
            },
        ],
    })
}
