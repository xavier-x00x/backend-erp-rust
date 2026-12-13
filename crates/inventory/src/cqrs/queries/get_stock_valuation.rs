use crate::{
    domain::{inventory_report::StockValuationReport, report_filter::StockValuationFilter},
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;

pub struct GetStockValuationQuery(pub StockValuationFilter);

pub struct GetStockValuationHandler<'a> {
    repo: &'a dyn InventoryReportRepository,
}

impl<'a> GetStockValuationHandler<'a> {
    pub fn new(repo: &'a dyn InventoryReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetStockValuationQuery,
    ) -> Result<StockValuationReport, AppError> {
        self.repo.get_stock_valuation(&query.0).await
    }
}
