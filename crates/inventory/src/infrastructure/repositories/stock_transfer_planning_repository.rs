use crate::{
    domain::stock_transfer_planning::{StockTransferPlanning, StockTransferPlanningData},
    infrastructure::models::StockTransferPlanningRow,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use shared::{error::AppError, time_conv::ts_to_sql};
use sqlx::MySqlPool;
use std::convert::TryInto;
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
        _store_id: Uuid,
    ) -> Result<Vec<StockTransferPlanningData>, AppError> {
        // Simplified: no store_product_assortments table in Rust; return empty.
        Ok(vec![])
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
