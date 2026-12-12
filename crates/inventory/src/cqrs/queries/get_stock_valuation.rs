use crate::{
    domain::inventory_report::StockValuationReport,
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockValuationQuery {
    pub warehouse_id: Option<Uuid>,
}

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
        self.repo.get_stock_valuation(query.warehouse_id).await
    }
}
