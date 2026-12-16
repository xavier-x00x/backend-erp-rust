use crate::domain::pos_invoice::{PosInvoice, PosInvoiceItem};
use crate::infrastructure::models::{PosInvoiceItemRow, PosInvoiceRow};
use crate::ports::pos_invoice_repository::PosInvoiceRepository;
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
    uow::UnitOfWork,
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxPosInvoiceRepository {
    pool: MySqlPool,
}

impl SqlxPosInvoiceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PosInvoiceRepository for SqlxPosInvoiceRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<(PosInvoice, Vec<PosInvoiceItem>)>, AppError> {
        let row = sqlx::query_as::<_, PosInvoiceRow>(
            "SELECT id, pos_session_id, store_id, customer_id, server_user_id, subtotal, \
             discount_amount, tax_amount, total_amount, payment_method, status, is_z_closed, \
             voided_by_id, void_reason, voided_at, created_at FROM pos_invoices WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        let invoice: PosInvoice = row.try_into()?;

        let item_rows = sqlx::query_as::<_, PosInvoiceItemRow>(
            "SELECT id, pos_invoice_id, product_id, quantity, unit_price, total_price \
             FROM pos_invoice_items WHERE pos_invoice_id = ? ORDER BY id ASC",
        )
        .bind(id.to_string())
        .fetch_all(&self.pool)
        .await?;
        let items = item_rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<PosInvoiceItem>, AppError>>()?;

        Ok(Some((invoice, items)))
    }

    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<(PosInvoice, Vec<PosInvoiceItem>)>, AppError> {
        let row = sqlx::query_as::<_, PosInvoiceRow>(
            "SELECT id, pos_session_id, store_id, customer_id, server_user_id, subtotal, \
             discount_amount, tax_amount, total_amount, payment_method, status, is_z_closed, \
             voided_by_id, void_reason, voided_at, created_at FROM pos_invoices WHERE id = ? FOR UPDATE",
        )
        .bind(id.to_string())
        .fetch_optional(uow.conn())
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        let invoice: PosInvoice = row.try_into()?;

        let item_rows = sqlx::query_as::<_, PosInvoiceItemRow>(
            "SELECT id, pos_invoice_id, product_id, quantity, unit_price, total_price \
             FROM pos_invoice_items WHERE pos_invoice_id = ? ORDER BY id ASC",
        )
        .bind(id.to_string())
        .fetch_all(uow.conn())
        .await?;
        let items = item_rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<PosInvoiceItem>, AppError>>()?;

        Ok(Some((invoice, items)))
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PosInvoice>, AppError> {
        let rows = sqlx::query_as::<_, PosInvoiceRow>(
            "SELECT id, pos_session_id, store_id, customer_id, server_user_id, subtotal, \
             discount_amount, tax_amount, total_amount, payment_method, status, is_z_closed, \
             voided_by_id, void_reason, voided_at, created_at FROM pos_invoices ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn list_by_session(&self, session_id: Uuid) -> Result<Vec<PosInvoice>, AppError> {
        let rows = sqlx::query_as::<_, PosInvoiceRow>(
            "SELECT id, pos_session_id, store_id, customer_id, server_user_id, subtotal, \
             discount_amount, tax_amount, total_amount, payment_method, status, is_z_closed, \
             voided_by_id, void_reason, voided_at, created_at FROM pos_invoices WHERE pos_session_id = ? \
             ORDER BY created_at ASC, id ASC",
        )
        .bind(session_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn mark_void(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
        voided_by_id: Uuid,
        void_reason: &str,
        voided_at: jiff::Timestamp,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE pos_invoices SET status = ?, voided_by_id = ?, void_reason = ?, \
             voided_at = ? WHERE id = ?",
        )
        .bind(crate::domain::pos_invoice::STATUS_VOID)
        .bind(voided_by_id.to_string())
        .bind(void_reason)
        .bind(ts_to_sql(voided_at))
        .bind(id.to_string())
        .execute(uow.conn())
        .await
        .map_err(|err| map_foreign_key_violation(err, "pengguna tidak ditemukan"))?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("invoice tidak ditemukan"));
        }
        Ok(())
    }

    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        invoice: &PosInvoice,
        items: &[PosInvoiceItem],
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO pos_invoices (id, pos_session_id, store_id, customer_id, server_user_id, \
             subtotal, discount_amount, tax_amount, total_amount, payment_method, status, \
             is_z_closed, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(invoice.id.to_string())
        .bind(invoice.pos_session_id.to_string())
        .bind(invoice.store_id.map(|value| value.to_string()))
        .bind(invoice.customer_id.map(|value| value.to_string()))
        .bind(invoice.server_user_id.map(|value| value.to_string()))
        .bind(&invoice.subtotal)
        .bind(&invoice.discount_amount)
        .bind(&invoice.tax_amount)
        .bind(&invoice.total_amount)
        .bind(&invoice.payment_method)
        .bind(&invoice.status)
        .bind(invoice.is_z_closed)
        .bind(ts_to_sql(invoice.created_at))
        .execute(uow.conn())
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "sesi, customer, atau pengguna tidak ditemukan")
        })?;

        for item in items {
            sqlx::query(
                "INSERT INTO pos_invoice_items (id, pos_invoice_id, product_id, quantity, \
                 unit_price, total_price) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(item.pos_invoice_id.to_string())
            .bind(item.product_id.to_string())
            .bind(&item.quantity)
            .bind(&item.unit_price)
            .bind(&item.total_price)
            .execute(uow.conn())
            .await
            .map_err(|err| map_foreign_key_violation(err, "produk tidak ditemukan"))?;
        }

        Ok(())
    }
}
