//! Implementasi [`PurchaseInvoiceRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::purchase_invoice::PurchaseInvoice, infrastructure::models::PurchaseInvoiceRow,
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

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
             status, total_amount, tax_amount, notes, created_by, created_at, updated_at \
             FROM purchase_invoices WHERE id = ?",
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
             status, total_amount, tax_amount, notes, created_by, created_at, updated_at \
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
}
