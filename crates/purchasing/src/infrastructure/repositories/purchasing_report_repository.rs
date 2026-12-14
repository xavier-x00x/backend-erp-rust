//! Implementasi [`PurchasingReportRepository`] dengan sqlx dan MySQL.
//!
//! Semua query hanya memakai tabel milik modul purchasing.

use crate::{
    domain::purchasing_report::{
        ProductPurchaseAnalysis, ProductPurchaseItem, PurchaseSummaryItem, PurchasingSummary,
        UnfulfilledOrderItem, UnfulfilledOrders,
    },
    ports::purchasing_report_repository::PurchasingReportRepository,
};
use bigdecimal::BigDecimal;
use jiff::civil::Date;
use shared::{
    error::AppError,
    time_conv::{date_to_sql, sql_to_date},
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository laporan pembelian berbasis pool MySQL bersama.
pub struct SqlxPurchasingReportRepository {
    pool: MySqlPool,
}

impl SqlxPurchasingReportRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct SummaryRow {
    supplier_id: String,
    supplier_code: String,
    supplier_name: String,
    total_invoices: i64,
    total_amount: BigDecimal,
    total_paid: BigDecimal,
    total_remaining: BigDecimal,
}

#[derive(sqlx::FromRow)]
struct ProductRow {
    product_id: String,
    total_quantity: BigDecimal,
    total_value: BigDecimal,
}

#[derive(sqlx::FromRow)]
struct UnfulfilledRow {
    purchase_order_id: String,
    reference_number: String,
    supplier_id: String,
    status: String,
    expected_delivery: Option<time::Date>,
    product_id: String,
    quantity_ordered: BigDecimal,
    quantity_received: BigDecimal,
    unit_price: BigDecimal,
}

#[async_trait::async_trait]
impl PurchasingReportRepository for SqlxPurchasingReportRepository {
    async fn summary(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<PurchasingSummary, AppError> {
        let supplier_id = supplier_id.map(|value| value.to_string());
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT pi.supplier_id, s.code AS supplier_code, s.name AS supplier_name, \
             COUNT(pi.id) AS total_invoices, \
             COALESCE(SUM(pi.total_amount), 0) AS total_amount, \
             COALESCE(SUM(pi.paid_amount), 0) AS total_paid, \
             COALESCE(SUM(pi.total_amount - pi.paid_amount), 0) AS total_remaining \
             FROM purchase_invoices pi JOIN suppliers s ON s.id = pi.supplier_id \
             WHERE pi.issue_date >= ? AND pi.issue_date <= ? \
             AND (? IS NULL OR pi.supplier_id = ?) \
             GROUP BY pi.supplier_id, s.code, s.name \
             ORDER BY total_amount DESC",
        )
        .bind(date_to_sql(start_date))
        .bind(date_to_sql(end_date))
        .bind(supplier_id.as_deref())
        .bind(supplier_id.as_deref())
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::with_capacity(rows.len());
        let (mut total_invoices, mut total_amount, mut total_paid, mut total_remaining) = (
            0,
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
        );

        for row in rows {
            total_invoices += row.total_invoices;
            total_amount += row.total_amount.clone();
            total_paid += row.total_paid.clone();
            total_remaining += row.total_remaining.clone();

            items.push(PurchaseSummaryItem {
                supplier_id: parse_uuid(&row.supplier_id)?,
                supplier_code: row.supplier_code,
                supplier_name: row.supplier_name,
                total_invoices: row.total_invoices,
                total_amount: row.total_amount,
                total_paid: row.total_paid,
                total_remaining: row.total_remaining,
            });
        }

        Ok(PurchasingSummary {
            start_date,
            end_date,
            total_invoices,
            total_amount,
            total_paid,
            total_remaining,
            items,
        })
    }

    async fn product_analysis(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<ProductPurchaseAnalysis, AppError> {
        let supplier_id = supplier_id.map(|value| value.to_string());
        let rows = sqlx::query_as::<_, ProductRow>(
            "SELECT pii.product_id, \
             CAST(COALESCE(SUM(pii.quantity), 0) AS DECIMAL(15,3)) AS total_quantity, \
             COALESCE(SUM(pii.total_price), 0) AS total_value \
             FROM purchase_invoice_items pii \
             JOIN purchase_invoices pi ON pi.id = pii.purchase_invoice_id \
             WHERE pi.issue_date >= ? AND pi.issue_date <= ? \
             AND (? IS NULL OR pi.supplier_id = ?) \
             GROUP BY pii.product_id ORDER BY total_value DESC",
        )
        .bind(date_to_sql(start_date))
        .bind(date_to_sql(end_date))
        .bind(supplier_id.as_deref())
        .bind(supplier_id.as_deref())
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::with_capacity(rows.len());
        let mut total_quantity = BigDecimal::from(0);
        let mut total_value = BigDecimal::from(0);

        for row in rows {
            total_quantity += row.total_quantity.clone();
            total_value += row.total_value.clone();

            let average_unit_price = if row.total_quantity > 0 {
                (row.total_value.clone() / row.total_quantity.clone()).with_scale(2)
            } else {
                BigDecimal::from(0)
            };

            items.push(ProductPurchaseItem {
                product_id: parse_uuid(&row.product_id)?,
                total_quantity: row.total_quantity,
                total_value: row.total_value,
                average_unit_price,
            });
        }

        Ok(ProductPurchaseAnalysis {
            start_date,
            end_date,
            total_products: items.len() as i64,
            total_quantity,
            total_value,
            items,
        })
    }

    async fn unfulfilled_orders(
        &self,
        start_date: Date,
        end_date: Date,
        supplier_id: Option<Uuid>,
    ) -> Result<UnfulfilledOrders, AppError> {
        let supplier_id = supplier_id.map(|value| value.to_string());
        let rows = sqlx::query_as::<_, UnfulfilledRow>(
            "SELECT po.id AS purchase_order_id, po.reference_number, po.supplier_id, po.status, \
             po.expected_delivery, poi.product_id, \
             CAST(poi.quantity AS DECIMAL(15,3)) AS quantity_ordered, \
             CAST(COALESCE(SUM(CASE WHEN gr.status = 'received' \
                 THEN gri.quantity - gri.rejected_quantity ELSE 0 END), 0) AS DECIMAL(15,3)) \
                 AS quantity_received, \
             poi.unit_price \
             FROM purchase_order_items poi \
             JOIN purchase_orders po ON po.id = poi.purchase_order_id \
             LEFT JOIN goods_receipt_items gri ON gri.purchase_order_item_id = poi.id \
             LEFT JOIN goods_receipts gr ON gr.id = gri.goods_receipt_id \
             WHERE po.created_at >= ? AND po.created_at <= ? \
             AND po.status IN ('approved', 'partially_received') \
             AND (? IS NULL OR po.supplier_id = ?) \
             GROUP BY po.id, po.reference_number, po.supplier_id, po.status, \
             po.expected_delivery, poi.product_id, poi.quantity, poi.unit_price \
             ORDER BY po.created_at ASC, po.reference_number ASC",
        )
        .bind(format!("{} 00:00:00", start_date))
        .bind(format!("{} 23:59:59", end_date))
        .bind(supplier_id.as_deref())
        .bind(supplier_id.as_deref())
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::new();
        let (mut ordered_value, mut received_value, mut unfulfilled_value) = (
            BigDecimal::from(0),
            BigDecimal::from(0),
            BigDecimal::from(0),
        );
        let mut orders = std::collections::BTreeSet::new();

        for row in rows {
            let quantity_ordered = row.quantity_ordered;
            let quantity_received = if row.quantity_received > quantity_ordered {
                quantity_ordered.clone()
            } else {
                row.quantity_received.clone()
            };
            let quantity_remaining = &quantity_ordered - &quantity_received;
            if quantity_remaining <= 0 {
                continue;
            }

            let remaining_amount = row.unit_price.clone() * quantity_remaining.clone();
            ordered_value += row.unit_price.clone() * quantity_ordered.clone();
            received_value += row.unit_price.clone() * quantity_received.clone();
            unfulfilled_value += remaining_amount.clone();
            orders.insert(row.purchase_order_id.clone());

            items.push(UnfulfilledOrderItem {
                purchase_order_id: parse_uuid(&row.purchase_order_id)?,
                reference_number: row.reference_number,
                supplier_id: parse_uuid(&row.supplier_id)?,
                status: row.status,
                expected_delivery: row.expected_delivery.map(sql_to_date).transpose()?,
                product_id: parse_uuid(&row.product_id)?,
                quantity_ordered,
                quantity_received,
                quantity_remaining,
                unit_price: row.unit_price,
                outstanding_amount: remaining_amount,
            });
        }

        Ok(UnfulfilledOrders {
            start_date,
            end_date,
            total_orders: orders.len() as i64,
            total_ordered_value: ordered_value,
            total_received_value: received_value,
            total_unfulfilled_value: unfulfilled_value,
            items,
        })
    }
}

fn parse_uuid(value: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(value).map_err(|_| AppError::Internal(anyhow::anyhow!("id tidak valid")))
}
