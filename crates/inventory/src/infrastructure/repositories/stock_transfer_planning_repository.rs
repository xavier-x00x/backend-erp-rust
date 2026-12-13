use crate::{
    domain::stock_transfer_planning::{StockTransferPlanning, StockTransferPlanningData},
    infrastructure::models::StockTransferPlanningRow,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use shared::{error::AppError, time_conv::ts_to_sql, uow::UnitOfWork};
use sqlx::MySqlPool;
use std::convert::TryInto;
use std::str::FromStr;
use uuid::Uuid;

pub struct SqlxStockTransferPlanningRepository {
    pool: MySqlPool,
}

impl SqlxStockTransferPlanningRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StockTransferPlanningRepository for SqlxStockTransferPlanningRepository {
    async fn find_planning_data(
        &self,
        store_id: Uuid,
    ) -> Result<Vec<StockTransferPlanningData>, AppError> {
        let dest_wh: Option<String> = sqlx::query_scalar(
            "SELECT id FROM warehouses WHERE store_id = ? AND is_active = TRUE ORDER BY created_at ASC LIMIT 1",
        )
        .bind(store_id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        let dest_wh = match dest_wh {
            Some(v) => v,
            None => return Ok(vec![]),
        };

        let mut src_wh: Option<String> = sqlx::query_scalar(
            "SELECT id FROM warehouses WHERE store_id IS NULL AND is_active = TRUE ORDER BY created_at ASC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;
        if src_wh.is_none() {
            let rows: Vec<(String, Option<String>)> =
                sqlx::query_as("SELECT id, store_id FROM warehouses WHERE is_active = TRUE")
                    .fetch_all(&self.pool)
                    .await?;
            for (id, sid) in rows {
                if id == dest_wh {
                    continue;
                }
                if sid.as_deref() == Some(store_id.to_string().as_str()) {
                    continue;
                }
                src_wh = Some(id);
                break;
            }
        }
        let src_wh = match src_wh {
            Some(v) => v,
            None => return Ok(vec![]),
        };

        let has_base_uom: bool = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = 'products' AND column_name = 'base_uom_id'",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0) > 0;

        let assortment_rows: Vec<(String, Option<String>, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT product_id, CAST(average_daily_sales AS CHAR), CAST(safety_stock_qty AS CHAR), CAST(max_stock_qty AS CHAR), COALESCE(source_warehouse_id, '') FROM store_product_assortments WHERE store_id = ? AND supply_source = 'CENTRAL_DC' AND deleted_at IS NULL"
        )
        .bind(store_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        if !assortment_rows.is_empty() {
            let mut list = Vec::new();
            for (pid_str, avg, safety, maxq, src_override) in assortment_rows {
                let product_id = match Uuid::parse_str(&pid_str) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let prod: Option<String> =
                    sqlx::query_scalar("SELECT name FROM products WHERE id = ?")
                        .bind(&pid_str)
                        .fetch_optional(&self.pool)
                        .await?;
                let product_name = match prod {
                    Some(v) => v,
                    None => continue,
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
                let uom_code: Option<String> =
                    sqlx::query_scalar("SELECT code FROM uoms WHERE id = ?")
                        .bind(uom_id.to_string())
                        .fetch_optional(&self.pool)
                        .await
                        .unwrap_or(None);

                let src_wh_use = if let Some(v) = src_override
                    && !v.is_empty()
                {
                    v
                } else {
                    src_wh.clone()
                };

                let current_stock: Option<bigdecimal::BigDecimal> = sqlx::query_scalar(
                    "SELECT quantity - reserved_qty FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
                )
                .bind(&dest_wh)
                .bind(&pid_str)
                .fetch_optional(&self.pool)
                .await
                .unwrap_or(None);

                let dc_available_stock: Option<bigdecimal::BigDecimal> = sqlx::query_scalar(
                    "SELECT quantity - reserved_qty FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
                )
                .bind(&src_wh_use)
                .bind(&pid_str)
                .fetch_optional(&self.pool)
                .await
                .unwrap_or(None);

                let has_bom: bool = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM product_compositions \
                     WHERE parent_product_id = ? AND deleted_at IS NULL",
                )
                .bind(&pid_str)
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0)
                    > 0;

                let avg_dec = avg
                    .and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                    .unwrap_or_else(|| bigdecimal::BigDecimal::from(0));
                let safety_dec = safety
                    .and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                    .unwrap_or_else(|| bigdecimal::BigDecimal::from(0));
                let max_dec = maxq
                    .and_then(|v| bigdecimal::BigDecimal::from_str(&v).ok())
                    .unwrap_or_else(|| bigdecimal::BigDecimal::from(0));

                list.push(StockTransferPlanningData {
                    store_id,
                    destination_warehouse_id: Uuid::parse_str(&dest_wh).unwrap_or(Uuid::nil()),
                    source_warehouse_id: Uuid::parse_str(&src_wh_use).unwrap_or(Uuid::nil()),
                    product_id,
                    product_name,
                    uom_id,
                    uom_code: uom_code.unwrap_or_else(|| "PCS".to_string()),
                    default_lead_time_days: 2,
                    average_daily_sales: avg_dec,
                    safety_stock_qty: safety_dec,
                    max_stock_qty: max_dec,
                    current_stock: current_stock.unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                    dc_available_stock: dc_available_stock
                        .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                    has_bom,
                });
            }
            return Ok(list);
        }

        let mut product_ids: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT product_id FROM inventory_stocks WHERE warehouse_id = ?",
        )
        .bind(&dest_wh)
        .fetch_all(&self.pool)
        .await?;
        let src_ids: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT product_id FROM inventory_stocks WHERE warehouse_id = ?",
        )
        .bind(&src_wh)
        .fetch_all(&self.pool)
        .await?;
        for id in src_ids {
            if !product_ids.contains(&id) {
                product_ids.push(id);
            }
        }

        let mut list = Vec::new();
        for pid_str in product_ids {
            let product_id = match Uuid::parse_str(&pid_str) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let prod: Option<String> = sqlx::query_scalar("SELECT name FROM products WHERE id = ?")
                .bind(&pid_str)
                .fetch_optional(&self.pool)
                .await?;
            let product_name = match prod {
                Some(v) => v,
                None => continue,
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
                .await
                .unwrap_or(None);

            let current_stock: Option<bigdecimal::BigDecimal> = sqlx::query_scalar(
                "SELECT quantity - reserved_qty FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
            )
            .bind(&dest_wh)
            .bind(&pid_str)
            .fetch_optional(&self.pool)
            .await
            .unwrap_or(None);

            let dc_available_stock: Option<bigdecimal::BigDecimal> = sqlx::query_scalar(
                "SELECT quantity - reserved_qty FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
            )
            .bind(&src_wh)
            .bind(&pid_str)
            .fetch_optional(&self.pool)
            .await
            .unwrap_or(None);

            let has_bom: bool = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM product_compositions \
                 WHERE parent_product_id = ? AND deleted_at IS NULL",
            )
            .bind(&pid_str)
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0)
                > 0;

            list.push(StockTransferPlanningData {
                store_id,
                destination_warehouse_id: Uuid::parse_str(&dest_wh).unwrap_or(Uuid::nil()),
                source_warehouse_id: Uuid::parse_str(&src_wh).unwrap_or(Uuid::nil()),
                product_id,
                product_name,
                uom_id,
                uom_code: uom_code.unwrap_or_else(|| "PCS".to_string()),
                default_lead_time_days: 1,
                average_daily_sales: bigdecimal::BigDecimal::from(0),
                safety_stock_qty: bigdecimal::BigDecimal::from(0),
                max_stock_qty: bigdecimal::BigDecimal::from(100),
                current_stock: current_stock.unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                dc_available_stock: dc_available_stock
                    .unwrap_or_else(|| bigdecimal::BigDecimal::from(0)),
                has_bom,
            });
        }
        Ok(list)
    }

    async fn save(&self, plan: &StockTransferPlanning) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO stock_transfer_plannings (id, store_id, destination_warehouse_id, source_warehouse_id, \
             product_id, product_name, uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, \
             max_stock_qty, reorder_point, average_daily_sales, lead_time_days, lead_time_demand, \
             dc_available_stock, dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, \
             is_selected, calculated_date, status, processed_by, processed_at, stock_transfer_id, \
             production_plan_id, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(plan.id.to_string())
        .bind(plan.store_id.to_string())
        .bind(plan.destination_warehouse_id.to_string())
        .bind(plan.source_warehouse_id.to_string())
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
        .bind(&plan.dc_available_stock)
        .bind(&plan.dc_deficit_qty)
        .bind(plan.has_bom)
        .bind(&plan.recommended_transfer_qty)
        .bind(&plan.transfer_qty)
        .bind(plan.is_selected)
        .bind(ts_to_sql(plan.calculated_date))
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.stock_transfer_id.map(|v| v.to_string()))
        .bind(plan.production_plan_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.created_at))
        .bind(ts_to_sql(plan.updated_at))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn save_batch(&self, plans: &[StockTransferPlanning]) -> Result<(), AppError> {
        for p in plans {
            self.save(p).await?;
        }
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockTransferPlanning>, AppError> {
        let row = sqlx::query_as::<_, StockTransferPlanningRow>(
            "SELECT id, store_id, destination_warehouse_id, source_warehouse_id, product_id, product_name, \
             uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
             reorder_point, average_daily_sales, lead_time_days, lead_time_demand, dc_available_stock, \
             dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, is_selected, \
             calculated_date, status, processed_by, processed_at, stock_transfer_id, production_plan_id, \
             created_at, updated_at \
             FROM stock_transfer_plannings WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }

    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StockTransferPlanning>, AppError> {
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
    ) -> Result<Vec<StockTransferPlanning>, AppError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let mut out = Vec::new();
        for id in ids {
            let row = sqlx::query_as::<_, StockTransferPlanningRow>(
                "SELECT id, store_id, destination_warehouse_id, source_warehouse_id, product_id, product_name, \
                 uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
                 reorder_point, average_daily_sales, lead_time_days, lead_time_demand, dc_available_stock, \
                 dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, is_selected, \
                 calculated_date, status, processed_by, processed_at, stock_transfer_id, production_plan_id, \
                 created_at, updated_at \
                 FROM stock_transfer_plannings WHERE id = ? FOR UPDATE",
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
        store_id: Option<Uuid>,
        source_warehouse_id: Option<Uuid>,
    ) -> Result<Vec<StockTransferPlanning>, AppError> {
        let rows = sqlx::query_as::<_, StockTransferPlanningRow>(
            "SELECT id, store_id, destination_warehouse_id, source_warehouse_id, product_id, product_name, \
             uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
             reorder_point, average_daily_sales, lead_time_days, lead_time_demand, dc_available_stock, \
             dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, is_selected, \
             calculated_date, status, processed_by, processed_at, stock_transfer_id, production_plan_id, \
             created_at, updated_at \
             FROM stock_transfer_plannings WHERE status = 'PENDING' \
             AND (? IS NULL OR store_id = ?) AND (? IS NULL OR source_warehouse_id = ?) \
             ORDER BY calculated_date DESC, id ASC",
        )
        .bind(store_id.map(|v| v.to_string()))
        .bind(store_id.map(|v| v.to_string()))
        .bind(source_warehouse_id.map(|v| v.to_string()))
        .bind(source_warehouse_id.map(|v| v.to_string()))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn find_all(&self) -> Result<Vec<StockTransferPlanning>, AppError> {
        let rows = sqlx::query_as::<_, StockTransferPlanningRow>(
            "SELECT id, store_id, destination_warehouse_id, source_warehouse_id, product_id, product_name, \
             uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
             reorder_point, average_daily_sales, lead_time_days, lead_time_demand, dc_available_stock, \
             dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, is_selected, \
             calculated_date, status, processed_by, processed_at, stock_transfer_id, production_plan_id, \
             created_at, updated_at \
             FROM stock_transfer_plannings ORDER BY calculated_date DESC, id ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn find_all_filtered(
        &self,
        filter: &crate::domain::report_filter::DocumentListFilter,
    ) -> Result<(Vec<StockTransferPlanning>, u64), AppError> {
        let pattern = filter.product_name.as_ref().map(|v| format!("%{}%", v));
        let rows = sqlx::query_as::<_, StockTransferPlanningRow>(
            "SELECT id, store_id, destination_warehouse_id, source_warehouse_id, product_id, product_name, \
             uom_id, uom_code, current_stock, safety_stock, dynamic_safety_stock, max_stock_qty, \
             reorder_point, average_daily_sales, lead_time_days, lead_time_demand, dc_available_stock, \
             dc_deficit_qty, has_bom, recommended_transfer_qty, transfer_qty, is_selected, \
             calculated_date, status, processed_by, processed_at, stock_transfer_id, production_plan_id, \
             created_at, updated_at \
             FROM stock_transfer_plannings \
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
            "SELECT COUNT(*) FROM stock_transfer_plannings \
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
            .collect::<Result<Vec<StockTransferPlanning>, _>>()?;
        Ok((items, total.max(0) as u64))
    }

    async fn update(&self, plan: &StockTransferPlanning) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE stock_transfer_plannings SET transfer_qty=?, is_selected=?, status=?, processed_by=?, \
             processed_at=?, stock_transfer_id=?, production_plan_id=?, updated_at=? WHERE id=?",
        )
        .bind(&plan.transfer_qty)
        .bind(plan.is_selected)
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.stock_transfer_id.map(|v| v.to_string()))
        .bind(plan.production_plan_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.updated_at))
        .bind(plan.id.to_string())
        .execute(&self.pool)
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("rencana mutasi DC tidak ditemukan"));
        }
        Ok(())
    }

    async fn update_in_uow(
        &self,
        uow: &mut UnitOfWork<'_>,
        plan: &StockTransferPlanning,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE stock_transfer_plannings SET transfer_qty=?, is_selected=?, status=?, processed_by=?, \
             processed_at=?, stock_transfer_id=?, production_plan_id=?, updated_at=? WHERE id=?",
        )
        .bind(&plan.transfer_qty)
        .bind(plan.is_selected)
        .bind(&plan.status)
        .bind(plan.processed_by.map(|v| v.to_string()))
        .bind(plan.processed_at.map(ts_to_sql))
        .bind(plan.stock_transfer_id.map(|v| v.to_string()))
        .bind(plan.production_plan_id.map(|v| v.to_string()))
        .bind(ts_to_sql(plan.updated_at))
        .bind(plan.id.to_string())
        .execute(uow.conn())
        .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("rencana mutasi DC tidak ditemukan"));
        }
        Ok(())
    }

    async fn update_batch(&self, plans: &[StockTransferPlanning]) -> Result<(), AppError> {
        for p in plans {
            self.update(p).await?;
        }
        Ok(())
    }

    async fn delete_by_date(&self, store_id: Uuid, date: &str) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM stock_transfer_plannings WHERE store_id = ? AND DATE(calculated_date) = ?",
        )
        .bind(store_id.to_string())
        .bind(date)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
