use crate::domain::stock_adjustment::StockAdjustment;
use crate::domain::stock_disposal::StockDisposal;
use crate::domain::store::Store;
use crate::domain::warehouse::Warehouse;
use crate::domain::work_center::WorkCenter;
use crate::infrastructure::models::{
    StockAdjustmentRow, StockDisposalRow, StoreRow, WarehouseRow, WorkCenterRow,
};
use shared::{error::AppError, time_conv::sql_to_ts};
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
