use crate::domain::inventory_report::*;
use crate::domain::report_filter::{
    DeadStockFilter, LowStockFilter, StockMovementFilter, StockValuationFilter,
    UnfulfilledTransferFilter,
};
use shared::error::AppError;

#[async_trait::async_trait]
pub trait InventoryReportRepository: Send + Sync {
    async fn get_stock_valuation(
        &self,
        filter: &StockValuationFilter,
    ) -> Result<StockValuationReport, AppError>;

    async fn get_stock_movement(
        &self,
        filter: &StockMovementFilter,
    ) -> Result<StockMovementReport, AppError>;

    async fn get_low_stock_alerts(
        &self,
        filter: &LowStockFilter,
    ) -> Result<Vec<LowStockAlertItem>, AppError>;

    async fn get_unfulfilled_transfers(
        &self,
        filter: &UnfulfilledTransferFilter,
    ) -> Result<UnfulfilledTransferReport, AppError>;

    async fn get_dead_stock_report(
        &self,
        filter: &DeadStockFilter,
    ) -> Result<DeadStockReport, AppError>;
}
