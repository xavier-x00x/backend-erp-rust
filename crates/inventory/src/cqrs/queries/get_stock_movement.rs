use crate::{
    domain::inventory_report::StockMovementReport,
    ports::inventory_report_repository::InventoryReportRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockMovementQuery {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
}

pub struct GetStockMovementHandler<'a> {
    repo: &'a dyn InventoryReportRepository,
}

impl<'a> GetStockMovementHandler<'a> {
    pub fn new(repo: &'a dyn InventoryReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetStockMovementQuery,
    ) -> Result<StockMovementReport, AppError> {
        self.repo
            .get_stock_movement(
                query.warehouse_id,
                query.product_id,
                query.start_date,
                query.end_date,
            )
            .await
    }
}
