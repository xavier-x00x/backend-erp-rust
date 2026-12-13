use crate::{
    domain::{inventory_report::StockMovementReport, report_filter::StockMovementFilter},
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;

pub struct GetStockMovementQuery(pub StockMovementFilter);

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
        self.repo.get_stock_movement(&query.0).await
    }
}
