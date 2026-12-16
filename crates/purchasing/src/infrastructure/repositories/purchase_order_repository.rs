//! Implementasi [`PurchaseOrderRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::purchase_order::{PurchaseOrder, STATUS_DRAFT},
    infrastructure::models::PurchaseOrderRow,
    ports::purchase_order_repository::{
        PurchaseOrderNotificationData, PurchaseOrderNotificationItem, PurchaseOrderRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository pesanan pembelian berbasis pool MySQL bersama.
pub struct SqlxPurchaseOrderRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseOrderRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseOrderRepository for SqlxPurchaseOrderRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, AppError> {
        let row = sqlx::query_as::<_, PurchaseOrderRow>(
            "SELECT id, supplier_id, reference_number, status, total_amount, tax_amount, \
             discount_amount, notes, created_by, expected_delivery, warehouse_id, notification_method, \
             notification_status, sent_at, created_at, updated_at \
             FROM purchase_orders WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PurchaseOrder>, AppError> {
        let rows = sqlx::query_as::<_, PurchaseOrderRow>(
            "SELECT id, supplier_id, reference_number, status, total_amount, tax_amount, \
             discount_amount, notes, created_by, expected_delivery, warehouse_id, notification_method, \
             notification_status, sent_at, created_at, updated_at \
             FROM purchase_orders ORDER BY created_at DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, order: &PurchaseOrder) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO purchase_orders (id, supplier_id, reference_number, status, total_amount, \
             tax_amount, discount_amount, notes, created_by, expected_delivery, warehouse_id, \
             notification_method, notification_status, sent_at, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(order.id.to_string())
        .bind(order.supplier_id.to_string())
        .bind(&order.reference_number)
        .bind(&order.status)
        .bind(&order.total_amount)
        .bind(&order.tax_amount)
        .bind(&order.discount_amount)
        .bind(&order.notes)
        .bind(order.created_by.map(|value| value.to_string()))
        .bind(order.expected_delivery.map(date_to_sql))
        .bind(order.warehouse_id.map(|value| value.to_string()))
        .bind(&order.notification_method)
        .bind(&order.notification_status)
        .bind(order.sent_at.map(ts_to_sql))
        .bind(ts_to_sql(order.created_at))
        .bind(ts_to_sql(order.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor referensi PO sudah dipakai",
                "supplier atau pengguna tidak ditemukan",
            )
        })?;

        Ok(())
    }

    async fn approve(&self, order: &PurchaseOrder) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE purchase_orders SET status = ?, updated_at = ?, notification_method = ?, \
             notification_status = ?, sent_at = ? WHERE id = ? AND status = ?",
        )
        .bind(&order.status)
        .bind(ts_to_sql(order.updated_at))
        .bind(&order.notification_method)
        .bind(&order.notification_status)
        .bind(order.sent_at.map(ts_to_sql))
        .bind(order.id.to_string())
        .bind(STATUS_DRAFT)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict("pesanan sudah disetujui"));
        }

        Ok(())
    }

    async fn find_notification_data(
        &self,
        id: Uuid,
    ) -> Result<Option<PurchaseOrderNotificationData>, AppError> {
        let Some(order) = self.find_by_id(id).await? else {
            return Ok(None);
        };

        let supplier: Option<(
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = sqlx::query_as(
            "SELECT s.name, s.address, s.phone, s.email, u.full_name \
             FROM purchase_orders po \
             JOIN suppliers s ON s.id = po.supplier_id \
             LEFT JOIN users u ON u.id = po.approved_by \
             WHERE po.id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        let Some((
            supplier_name,
            supplier_address,
            supplier_phone,
            supplier_email,
            approved_by_name,
        )) = supplier
        else {
            return Ok(None);
        };

        let item_rows: Vec<(String, BigDecimal, BigDecimal, BigDecimal)> = sqlx::query_as(
            "SELECT p.name, poi.quantity, poi.unit_price, poi.total_price \
             FROM purchase_order_items poi \
             JOIN products p ON p.id = poi.product_id \
             WHERE poi.purchase_order_id = ? ORDER BY poi.id ASC",
        )
        .bind(id.to_string())
        .fetch_all(&self.pool)
        .await?;
        let items = item_rows
            .into_iter()
            .map(|(product_name, quantity, unit_price, total_price)| {
                PurchaseOrderNotificationItem {
                    product_name,
                    quantity,
                    unit_price,
                    total_price,
                }
            })
            .collect();

        Ok(Some(PurchaseOrderNotificationData {
            order,
            supplier_name,
            supplier_address,
            supplier_phone,
            supplier_email,
            approved_by_name,
            items,
        }))
    }

    async fn update_notification(&self, order: &PurchaseOrder) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE purchase_orders SET notification_status = ?, sent_at = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(&order.notification_status)
        .bind(order.sent_at.map(ts_to_sql))
        .bind(ts_to_sql(order.updated_at))
        .bind(order.id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("purchase order tidak ditemukan"));
        }
        Ok(())
    }
}
