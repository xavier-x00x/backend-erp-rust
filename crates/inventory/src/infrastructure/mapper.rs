use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::domain::production_batch::ProductionBatch;
use crate::domain::production_plan::ProductionPlan;
use crate::domain::stock_adjustment::StockAdjustment;
use crate::domain::stock_disposal::StockDisposal;
use crate::domain::stock_opname::StockOpname;
use crate::domain::stock_transfer_planning::StockTransferPlanning;
use crate::domain::store::Store;
use crate::domain::warehouse::Warehouse;
use crate::domain::work_center::WorkCenter;
use crate::infrastructure::models::{
    MonthlyApBalanceRow, ProductionBatchRow, ProductionPlanRow, StockAdjustmentRow,
    StockDisposalRow, StockOpnameRow, StockTransferPlanningRow, StoreRow, WarehouseRow,
    WorkCenterRow,
};
use shared::{
    error::AppError,
    time_conv::{sql_to_date, sql_to_ts},
};
use uuid::Uuid;

impl TryFrom<StoreRow> for Store {
    type Error = AppError;
    fn try_from(row: StoreRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id store tidak valid")))?,
            code: row.code,
            name: row.name,
            address: row.address,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<WarehouseRow> for Warehouse {
    type Error = AppError;
    fn try_from(row: WarehouseRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id warehouse tidak valid")))?,
            store_id: row
                .store_id
                .map(|v| Uuid::parse_str(&v))
                .transpose()
                .map_err(|_| {
                    AppError::Internal(anyhow::anyhow!("store_id warehouse tidak valid"))
                })?,
            code: row.code,
            name: row.name,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<WorkCenterRow> for WorkCenter {
    type Error = AppError;
    fn try_from(row: WorkCenterRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id work center tidak valid")))?,
            code: row.code,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<StockAdjustmentRow> for StockAdjustment {
    type Error = AppError;
    fn try_from(row: StockAdjustmentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id stock adjustment tidak valid"))
            })?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            quantity: row.quantity,
            reason: row.reason,
            reference_number: row.reference_number,
            adjusted_by: row.adjusted_by.and_then(|v| Uuid::parse_str(&v).ok()),
            notes: row.notes,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<StockDisposalRow> for StockDisposal {
    type Error = AppError;
    fn try_from(row: StockDisposalRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id stock disposal tidak valid"))
            })?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            quantity: row.quantity,
            reason: row.reason,
            reference_number: row.reference_number,
            disposed_by: row.disposed_by.and_then(|v| Uuid::parse_str(&v).ok()),
            notes: row.notes,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<StockOpnameRow> for StockOpname {
    type Error = AppError;
    fn try_from(row: StockOpnameRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id stock opname tidak valid")))?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            physical_count: row.physical_count,
            system_count: row.system_count,
            variance: row.variance,
            checked_by: row.checked_by.and_then(|v| Uuid::parse_str(&v).ok()),
            status: row.status,
            notes: row.notes,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<ProductionBatchRow> for ProductionBatch {
    type Error = AppError;
    fn try_from(row: ProductionBatchRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id production batch tidak valid"))
            })?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            warehouse_id: row.warehouse_id.and_then(|v| Uuid::parse_str(&v).ok()),
            batch_number: row.batch_number,
            quantity_planned: row.quantity_planned,
            quantity_produced: row.quantity_produced,
            start_date: row.start_date.map(sql_to_ts).transpose()?,
            end_date: row.end_date.map(sql_to_ts).transpose()?,
            status: row.status,
            work_center_id: row.work_center_id.and_then(|v| Uuid::parse_str(&v).ok()),
            notes: row.notes,
            outputs: Vec::new(),
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<MonthlyApBalanceRow> for MonthlyApBalance {
    type Error = AppError;
    fn try_from(row: MonthlyApBalanceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id monthly ap balance tidak valid"))
            })?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse id tidak valid")))?,
            month: sql_to_date(row.month)?,
            total_amount: row.total_amount,
            paid_amount: row.paid_amount,
            remaining_amount: row.remaining_amount,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<ProductionPlanRow> for ProductionPlan {
    type Error = AppError;
    fn try_from(row: ProductionPlanRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id production plan tidak valid"))
            })?,
            warehouse_id: Uuid::parse_str(&row.warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("warehouse id tidak valid")))?,
            work_center_id: Uuid::parse_str(&row.work_center_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("work center id tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            product_name: row.product_name,
            uom_id: Uuid::parse_str(&row.uom_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("uom id tidak valid")))?,
            uom_code: row.uom_code,
            current_stock: row.current_stock,
            safety_stock: row.safety_stock,
            dynamic_safety_stock: row.dynamic_safety_stock,
            max_stock_qty: row.max_stock_qty,
            reorder_point: row.reorder_point,
            average_daily_sales: row.average_daily_sales,
            lead_time_days: row.lead_time_days,
            lead_time_demand: row.lead_time_demand,
            recommended_produce_qty: row.recommended_produce_qty,
            produce_qty: row.produce_qty,
            is_selected: row.is_selected,
            calculated_date: sql_to_ts(row.calculated_date)?,
            status: row.status,
            processed_by: row.processed_by.and_then(|v| Uuid::parse_str(&v).ok()),
            processed_at: row.processed_at.map(sql_to_ts).transpose()?,
            production_batch_id: row
                .production_batch_id
                .and_then(|v| Uuid::parse_str(&v).ok()),
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<StockTransferPlanningRow> for StockTransferPlanning {
    type Error = AppError;
    fn try_from(row: StockTransferPlanningRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id stp tidak valid")))?,
            store_id: Uuid::parse_str(&row.store_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store id tidak valid")))?,
            destination_warehouse_id: Uuid::parse_str(&row.destination_warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("dest wh tidak valid")))?,
            source_warehouse_id: Uuid::parse_str(&row.source_warehouse_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("src wh tidak valid")))?,
            product_id: Uuid::parse_str(&row.product_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("product id tidak valid")))?,
            product_name: row.product_name,
            uom_id: Uuid::parse_str(&row.uom_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("uom id tidak valid")))?,
            uom_code: row.uom_code,
            current_stock: row.current_stock,
            safety_stock: row.safety_stock,
            dynamic_safety_stock: row.dynamic_safety_stock,
            max_stock_qty: row.max_stock_qty,
            reorder_point: row.reorder_point,
            average_daily_sales: row.average_daily_sales,
            lead_time_days: row.lead_time_days,
            lead_time_demand: row.lead_time_demand,
            dc_available_stock: row.dc_available_stock,
            dc_deficit_qty: row.dc_deficit_qty,
            has_bom: row.has_bom,
            recommended_transfer_qty: row.recommended_transfer_qty,
            transfer_qty: row.transfer_qty,
            is_selected: row.is_selected,
            calculated_date: sql_to_ts(row.calculated_date)?,
            status: row.status,
            processed_by: row.processed_by.and_then(|v| Uuid::parse_str(&v).ok()),
            processed_at: row.processed_at.map(sql_to_ts).transpose()?,
            stock_transfer_id: row.stock_transfer_id.and_then(|v| Uuid::parse_str(&v).ok()),
            production_plan_id: row
                .production_plan_id
                .and_then(|v| Uuid::parse_str(&v).ok()),
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
