use crate::{
    domain::{inventory_report::DeadStockReport, report_filter::DeadStockFilter},
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;

pub struct GetDeadStockReportQuery(pub DeadStockFilter);

pub struct GetDeadStockReportHandler<'a> {
    repo: &'a dyn InventoryReportRepository,
}

impl<'a> GetDeadStockReportHandler<'a> {
    pub fn new(repo: &'a dyn InventoryReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetDeadStockReportQuery,
    ) -> Result<DeadStockReport, AppError> {
        self.repo.get_dead_stock_report(&query.0).await
    }
}
