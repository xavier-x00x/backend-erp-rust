use crate::domain::inventory_report::*;
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait InventoryReportRepository: Send + Sync {
    async fn get_stock_valuation(
        &self,
        warehouse_id: Option<Uuid>,
    ) -> Result<StockValuationReport, AppError>;

    async fn get_stock_movement(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
        start_date: Timestamp,
        end_date: Timestamp,
    ) -> Result<StockMovementReport, AppError>;

    async fn get_low_stock_alerts(
        &self,
        warehouse_id: Option<Uuid>,
        threshold: Option<BigDecimal>,
    ) -> Result<Vec<LowStockAlertItem>, AppError>;

    async fn get_unfulfilled_transfers(
        &self,
        source_warehouse_id: Option<Uuid>,
        destination_warehouse_id: Option<Uuid>,
        start_date: Timestamp,
        end_date: Timestamp,
    ) -> Result<UnfulfilledTransferReport, AppError>;

    async fn get_dead_stock_report(
        &self,
        warehouse_id: Option<Uuid>,
        category_id: Option<Uuid>,
        inactive_days: i64,
        classification: String,
    ) -> Result<DeadStockReport, AppError>;
}
