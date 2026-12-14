//! Implementasi [`PurchaseOrderPlanningRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    infrastructure::models::{PlanningCandidateRow, PurchaseOrderPlanningRow},
    ports::purchase_order_planning_repository::{
        PlanningCandidate, PurchaseOrderPlanningRepository,
    },
};
use shared::{
    error::{AppError, map_foreign_key_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository perencanaan PO berbasis pool MySQL bersama.
pub struct SqlxPurchaseOrderPlanningRepository {
    pool: MySqlPool,
}

impl SqlxPurchaseOrderPlanningRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl PurchaseOrderPlanningRepository for SqlxPurchaseOrderPlanningRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrderPlanning>, AppError> {
        let query = "SELECT id, store_id, product_id, product_supplier_id, supplier_id, current_stock, \
             safety_stock, reorder_point, average_daily_sales, lead_time_days, \
             recommended_order_qty, order_qty, status, processed_by, processed_at, \
             purchase_order_id, calculated_date, created_at, updated_at \
             FROM purchase_order_plannings WHERE id = ?";
        let row = sqlx::query_as::<_, PurchaseOrderPlanningRow>(query)
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn list(
        &self,
        store_id: Option<Uuid>,
        status: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError> {
        let query = "SELECT id, store_id, product_id, product_supplier_id, supplier_id, current_stock, \
             safety_stock, reorder_point, average_daily_sales, lead_time_days, \
             recommended_order_qty, order_qty, status, processed_by, processed_at, \
             purchase_order_id, calculated_date, created_at, updated_at \
             FROM purchase_order_plannings \
             WHERE (? IS NULL OR store_id = ?) AND (? IS NULL OR status = ?) \
             ORDER BY calculated_date DESC, id ASC LIMIT ? OFFSET ?";
        let store_id = store_id.map(|value| value.to_string());

        let rows = sqlx::query_as::<_, PurchaseOrderPlanningRow>(query)
            .bind(store_id.as_deref())
            .bind(store_id.as_deref())
            .bind(status)
            .bind(status)
            .bind(i64::from(limit))
            .bind(i64::from(offset))
            .fetch_all(&self.pool)
            .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn create(&self, planning: &PurchaseOrderPlanning) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO purchase_order_plannings (id, store_id, product_id, \
             product_supplier_id, supplier_id, current_stock, safety_stock, reorder_point, \
             average_daily_sales, lead_time_days, recommended_order_qty, order_qty, status, \
             calculated_date, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(planning.id.to_string())
        .bind(planning.store_id.map(|value| value.to_string()))
        .bind(planning.product_id.to_string())
        .bind(planning.product_supplier_id.to_string())
        .bind(planning.supplier_id.to_string())
        .bind(&planning.current_stock)
        .bind(&planning.safety_stock)
        .bind(&planning.reorder_point)
        .bind(&planning.average_daily_sales)
        .bind(planning.lead_time_days)
        .bind(&planning.recommended_order_qty)
        .bind(&planning.order_qty)
        .bind(&planning.status)
        .bind(ts_to_sql(planning.calculated_date))
        .bind(ts_to_sql(planning.created_at))
        .bind(ts_to_sql(planning.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "produk, supplier, atau gudang tidak ditemukan")
        })?;

        Ok(())
    }

    async fn update(&self, planning: &PurchaseOrderPlanning) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE purchase_order_plannings SET product_supplier_id = ?, supplier_id = ?, \
             order_qty = ?, status = ?, processed_by = ?, processed_at = ?, \
             purchase_order_id = ?, updated_at = ? WHERE id = ?",
        )
        .bind(planning.product_supplier_id.to_string())
        .bind(planning.supplier_id.to_string())
        .bind(&planning.order_qty)
        .bind(&planning.status)
        .bind(planning.processed_by.map(|value| value.to_string()))
        .bind(planning.processed_at.map(ts_to_sql))
        .bind(planning.purchase_order_id.map(|value| value.to_string()))
        .bind(ts_to_sql(planning.updated_at))
        .bind(planning.id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("perencanaan PO tidak ditemukan"));
        }

        Ok(())
    }

    async fn candidates(&self) -> Result<Vec<PlanningCandidate>, AppError> {
        let rows = sqlx::query_as::<_, PlanningCandidateRow>(
            "SELECT ps.id AS product_supplier_id, ps.product_id, ps.supplier_id, \
             ps.lead_time_days, ps.average_daily_sales, ps.safety_stock_quantity, \
             ps.max_stock_quantity \
             FROM product_suppliers ps \
             WHERE ps.is_active = TRUE ORDER BY ps.product_id ASC, ps.id ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| {
                Ok(PlanningCandidate {
                    product_supplier_id: parse_uuid(&row.product_supplier_id)?,
                    product_id: parse_uuid(&row.product_id)?,
                    supplier_id: parse_uuid(&row.supplier_id)?,
                    lead_time_days: row.lead_time_days,
                    average_daily_sales: row.average_daily_sales,
                    safety_stock_quantity: row.safety_stock_quantity,
                    max_stock_quantity: row.max_stock_quantity,
                })
            })
            .collect()
    }
}

fn parse_uuid(value: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(value).map_err(|_| AppError::Internal(anyhow::anyhow!("id tidak valid")))
}
