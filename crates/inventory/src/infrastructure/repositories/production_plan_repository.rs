use crate::{
    domain::production_plan::{ProductionPlan, ProductionPlanningData},
    infrastructure::models::ProductionPlanRow,
    ports::production_plan_repository::ProductionPlanRepository,
};
use shared::{error::AppError, time_conv::ts_to_sql, uow::UnitOfWork};
use sqlx::MySqlPool;
use std::convert::TryInto;
use std::str::FromStr;
use uuid::Uuid;

pub struct SqlxProductionPlanRepository {
    pool: MySqlPool,
}

impl SqlxProductionPlanRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ProductionPlanRepository for SqlxProductionPlanRepository {
    async fn find_planning_data(
        &self,
        warehouse_id: Uuid,
    ) -> Result<Vec<ProductionPlanningData>, AppError> {
        let fallback_work_center: Option<String> = sqlx::query_scalar(
            "SELECT id FROM work_centers WHERE is_active = TRUE ORDER BY created_at ASC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;

        let store_id: Option<String> =
            sqlx::query_scalar("SELECT store_id FROM warehouses WHERE id = ?")
                .bind(warehouse_id.to_string())
                .fetch_optional(&self.pool)
                .await?
                .flatten();

        let product_ids: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT parent_product_id FROM product_compositions WHERE deleted_at IS NULL",
        )
        .fetch_all(&self.pool)
        .await?;
        let has_base_uom: bool = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = 'products' AND column_name = 'base_uom_id'",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0) > 0;

        let mut list = Vec::new();
        for pid_str in product_ids {
            let product_id = match Uuid::parse_str(&pid_str) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let wc_id_str: Option<String> = sqlx::query_scalar(
                "SELECT work_center_id FROM product_compositions \
                 WHERE parent_product_id = ? AND deleted_at IS NULL AND work_center_id IS NOT NULL \
                 ORDER BY created_at ASC LIMIT 1",
            )
            .bind(&pid_str)
            .fetch_optional(&self.pool)
            .await?;
            let work_center_id = match wc_id_str.or_else(|| fallback_work_center.clone()) {
                Some(v) => Uuid::parse_str(&v).unwrap_or(Uuid::nil()),
                None => continue,
            };
            if work_center_id.is_nil() {
                continue;
            }

            let prod: Option<String> =
                sqlx::query_scalar("SELECT name FROM products WHERE id = ? AND is_active = TRUE")
                    .bind(&pid_str)
                    .fetch_optional(&self.pool)
                    .await?;
            let product_name = match prod {
                Some(v) => v,
                None => continue,
            };

            let spa: Option<(Option<String>, Option<String>, Option<String>)> =
                if let Some(store_id) = store_id.as_deref() {
                    sqlx::query_as(
                        "SELECT CAST(average_daily_sales AS CHAR), CAST(safety_stock_qty AS CHAR), \
                         CAST(max_stock_qty AS CHAR) \
                         FROM store_product_assortments \
                         WHERE store_id = ? AND product_id = ? AND supply_source = 'PRODUCTION' \
                           AND status = 'ACTIVE' AND deleted_at IS NULL \
                         ORDER BY updated_at DESC, created_at DESC, id DESC LIMIT 1",
                    )
                    .bind(store_id)
                    .bind(&pid_str)
                    .fetch_optional(&self.pool)
                    .await?
                } else {
                    None
                };
            let (average_daily_sales, safety_stock_qty, max_stock_qty) = match spa {
                Some((avg, safety, maxq)) => (
                    avg.and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                        .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                    safety
                        .and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                        .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                    maxq.and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                        .unwrap_or_else(|| bigdecimal::BigDecimal::from(100)),
                ),
                None => (
                    bigdecimal::BigDecimal::from(0),
                    bigdecimal::BigDecimal::from(0),
                    bigdecimal::BigDecimal::from(100),
                ),
            };

            let mut uom_id: Option<Uuid> = None;
            if has_base_uom {
                let base: Option<String> =
                    sqlx::query_scalar("SELECT base_uom_id FROM products WHERE id = ?")
                        .bind(&pid_str)
                        .fetch_optional(&self.pool)
                        .await
                        .unwrap_or(None);
                if let Some(v) = base
                    && let Ok(id) = Uuid::parse_str(&v)
                {
                    uom_id = Some(id);
                }
            }
            if uom_id.is_none() {
                let fallback: Option<String> =
                    sqlx::query_scalar("SELECT id FROM uoms ORDER BY created_at ASC LIMIT 1")
                        .fetch_optional(&self.pool)
                        .await
                        .unwrap_or(None);
                if let Some(v) = fallback
                    && let Ok(id) = Uuid::parse_str(&v)
                {
                    uom_id = Some(id);
                }
            }
            let uom_id = match uom_id {
                Some(v) => v,
                None => continue,
            };
            let uom_code: Option<String> = sqlx::query_scalar("SELECT code FROM uoms WHERE id = ?")
                .bind(uom_id.to_string())
                .fetch_optional(&self.pool)
                .await?;

            // Go memakai quantity saja; reserved_qty tidak mengurangi stok rencana produksi.
            let current_stock: Option<bigdecimal::BigDecimal> = sqlx::query_scalar(
                "SELECT CAST(quantity AS DECIMAL(15,3)) FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
            )
            .bind(warehouse_id.to_string())
            .bind(product_id.to_string())
            .fetch_optional(&self.pool)
            .await
            .unwrap_or(None);

            let pending_transfer_demand: bigdecimal::BigDecimal = sqlx::query_scalar(
                "SELECT COALESCE(SUM(transfer_qty), 0) FROM stock_transfer_plannings WHERE source_warehouse_id = ? AND product_id = ? AND status = 'PENDING'",
            )
            .bind(warehouse_id.to_string())
            .bind(product_id.to_string())
            .fetch_one(&self.pool)
            .await
            .unwrap_or(bigdecimal::BigDecimal::from(0));

            list.push(ProductionPlanningData {
                warehouse_id,
                work_center_id,
                product_id,
                product_name,
                uom_id,
                uom_code: uom_code.unwrap_or_else(|| "PCS".to_string()),
                default_lead_time_days: 1,
                average_daily_sales: average_daily_sales.clone(),
                safety_stock_qty: safety_stock_qty.clone(),
                max_stock_qty: max_stock_qty.clone(),
                current_stock: current_stock.unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                pending_transfer_demand,
            });
        }
        Ok(list)
    }

    async fn save(&self, plan: &ProductionPlan) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO production_plans (id, warehouse_id, work_center_id, product_id, product_name, \
             uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
             reorder_point, average_daily_sales, lead_time_days, lead_time_demand, \
             recommended_produce_qty, produce_qty, is_selected, calculated_date, status, \
             processed_by, processed_at, production_batch_id, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(plan.id.to_string())
        .bind(plan.warehouse_id.to_string())
        .bind(plan.work_center_id.to_string())
        .bind(plan.product_id.to_string())
        .bind(&plan.product_name)
        .bind(plan.uom_id.to_string())
        .bind(&plan.uom_code)
        .bind(&plan.current_stock)
        .bind(&plan.safety_stock)
        .bind(&plan.dynamic_safety_stock)
        .bind(&plan.max_stock_qty)
        .bind(&plan.reorder_point)
        .bind(&plan.average_daily_sales)
        .bind(plan.lead_time_days)
        .bind(&plan.lead_time_demand)
        .bind(&plan.recommended_produce_qty)
        .bind(&plan.produce_qty)
        .bind(plan.is_selected)
        .bind(ts_to_sql(plan.calculated_date))
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.production_batch_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.created_at))
        .bind(ts_to_sql(plan.updated_at))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn save_batch(&self, plans: &[ProductionPlan]) -> Result<(), AppError> {
        for p in plans {
            self.save(p).await?;
        }
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionPlan>, AppError> {
        let row = sqlx::query_as::<_, ProductionPlanRow>(
            "SELECT id, warehouse_id, work_center_id, product_id, product_name, uom_id, uom_code, \
             current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, reorder_point, \
             average_daily_sales, lead_time_days, lead_time_demand, recommended_produce_qty, \
             produce_qty, is_selected, calculated_date, status, processed_by, processed_at, \
             production_batch_id, created_at, updated_at \
             FROM production_plans WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ProductionPlan>, AppError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let mut out = Vec::new();
        for id in ids {
            if let Some(p) = self.find_by_id(*id).await? {
                out.push(p);
            }
        }
        Ok(out)
    }

    async fn find_by_ids_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        ids: &[Uuid],
    ) -> Result<Vec<ProductionPlan>, AppError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let mut out = Vec::new();
        for id in ids {
            let row = sqlx::query_as::<_, ProductionPlanRow>(
                "SELECT id, warehouse_id, work_center_id, product_id, product_name, uom_id, uom_code, \
                 current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, reorder_point, \
                 average_daily_sales, lead_time_days, lead_time_demand, recommended_produce_qty, \
                 produce_qty, is_selected, calculated_date, status, processed_by, processed_at, \
                 production_batch_id, created_at, updated_at \
                 FROM production_plans WHERE id = ? FOR UPDATE",
            )
            .bind(id.to_string())
            .fetch_optional(uow.conn())
            .await?;
            if let Some(row) = row {
                out.push(row.try_into()?);
            }
        }
        Ok(out)
    }

    async fn find_pending(
        &self,
        warehouse_id: Option<Uuid>,
        work_center_id: Option<Uuid>,
    ) -> Result<Vec<ProductionPlan>, AppError> {
        let rows = sqlx::query_as::<_, ProductionPlanRow>(
            "SELECT id, warehouse_id, work_center_id, product_id, product_name, uom_id, uom_code, \
             current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, reorder_point, \
             average_daily_sales, lead_time_days, lead_time_demand, recommended_produce_qty, \
             produce_qty, is_selected, calculated_date, status, processed_by, processed_at, \
             production_batch_id, created_at, updated_at \
             FROM production_plans WHERE status = 'PENDING' \
             AND (? IS NULL OR warehouse_id = ?) AND (? IS NULL OR work_center_id = ?) \
             ORDER BY calculated_date DESC, id ASC",
        )
        .bind(warehouse_id.map(|v| v.to_string()))
        .bind(warehouse_id.map(|v| v.to_string()))
        .bind(work_center_id.map(|v| v.to_string()))
        .bind(work_center_id.map(|v| v.to_string()))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn find_all(&self) -> Result<Vec<ProductionPlan>, AppError> {
        let rows = sqlx::query_as::<_, ProductionPlanRow>(
            "SELECT id, warehouse_id, work_center_id, product_id, product_name, uom_id, uom_code, \
             current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, reorder_point, \
             average_daily_sales, lead_time_days, lead_time_demand, recommended_produce_qty, \
             produce_qty, is_selected, calculated_date, status, processed_by, processed_at, \
             production_batch_id, created_at, updated_at \
             FROM production_plans ORDER BY calculated_date DESC, id ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn find_all_filtered(
        &self,
        filter: &crate::domain::report_filter::DocumentListFilter,
    ) -> Result<(Vec<ProductionPlan>, u64), AppError> {
        let pattern = filter.product_name.as_ref().map(|v| format!("%{}%", v));
        let rows = sqlx::query_as::<_, ProductionPlanRow>(
            "SELECT id, warehouse_id, work_center_id, product_id, product_name, uom_id, uom_code, \
             current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, reorder_point, \
             average_daily_sales, lead_time_days, lead_time_demand, recommended_produce_qty, \
             produce_qty, is_selected, calculated_date, status, processed_by, processed_at, \
             production_batch_id, created_at, updated_at \
             FROM production_plans \
             WHERE (? IS NULL OR status = ?) \
             AND (? IS NULL OR product_name LIKE ?) \
             AND (? IS NULL OR calculated_date >= ?) \
             AND (? IS NULL OR calculated_date <= ?) \
             ORDER BY calculated_date DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(filter.status.clone())
        .bind(filter.status.clone())
        .bind(pattern.clone())
        .bind(pattern)
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(i64::from(filter.limit().unwrap_or(u32::MAX)))
        .bind(i64::from(filter.offset()))
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM production_plans \
             WHERE (? IS NULL OR status = ?) \
             AND (? IS NULL OR product_name LIKE ?) \
             AND (? IS NULL OR calculated_date >= ?) \
             AND (? IS NULL OR calculated_date <= ?)",
        )
        .bind(filter.status.clone())
        .bind(filter.status.clone())
        .bind(filter.product_name.as_ref().map(|v| format!("%{}%", v)))
        .bind(filter.product_name.as_ref().map(|v| format!("%{}%", v)))
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.start_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .bind(filter.end_date.map(ts_to_sql))
        .fetch_one(&self.pool)
        .await?;

        let items = rows
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<ProductionPlan>, _>>()?;
        Ok((items, total.max(0) as u64))
    }

    async fn update(&self, plan: &ProductionPlan) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE production_plans SET product_name=?, uom_code=?, produce_qty=?, is_selected=?, \
             status=?, processed_by=?, processed_at=?, production_batch_id=?, updated_at=? \
             WHERE id=?",
        )
        .bind(&plan.product_name)
        .bind(&plan.uom_code)
        .bind(&plan.produce_qty)
        .bind(plan.is_selected)
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.production_batch_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.updated_at))
        .bind(plan.id.to_string())
        .execute(&self.pool)
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("rencana produksi tidak ditemukan"));
        }
        Ok(())
    }

    async fn update_in_uow(
        &self,
        uow: &mut UnitOfWork<'_>,
        plan: &ProductionPlan,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE production_plans SET product_name=?, uom_code=?, produce_qty=?, is_selected=?, \
             status=?, processed_by=?, processed_at=?, production_batch_id=?, updated_at=? \
             WHERE id=?",
        )
        .bind(&plan.product_name)
        .bind(&plan.uom_code)
        .bind(&plan.produce_qty)
        .bind(plan.is_selected)
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.production_batch_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.updated_at))
        .bind(plan.id.to_string())
        .execute(uow.conn())
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("rencana produksi tidak ditemukan"));
        }
        Ok(())
    }

    async fn update_batch(&self, plans: &[ProductionPlan]) -> Result<(), AppError> {
        for p in plans {
            self.update(p).await?;
        }
        Ok(())
    }

    async fn delete_by_date(&self, warehouse_id: Uuid, date: &str) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM production_plans WHERE warehouse_id = ? AND DATE(calculated_date) = ?",
        )
        .bind(warehouse_id.to_string())
        .bind(date)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
