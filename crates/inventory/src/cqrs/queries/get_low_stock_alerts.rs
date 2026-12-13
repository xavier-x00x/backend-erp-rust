use crate::{
    domain::{inventory_report::LowStockAlertItem, report_filter::LowStockFilter},
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;

pub struct GetLowStockAlertsQuery(pub LowStockFilter);

pub struct GetLowStockAlertsHandler<'a> {
    repo: &'a dyn InventoryReportRepository,
}

impl<'a> GetLowStockAlertsHandler<'a> {
    pub fn new(repo: &'a dyn InventoryReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetLowStockAlertsQuery,
    ) -> Result<Vec<LowStockAlertItem>, AppError> {
        self.repo.get_low_stock_alerts(&query.0).await
    }
}
