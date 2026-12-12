use crate::{
    domain::inventory_report::DeadStockReport,
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetDeadStockReportQuery {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub inactive_days: i64,
    pub classification: String,
}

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
        self.repo
            .get_dead_stock_report(
                query.warehouse_id,
                query.category_id,
                query.inactive_days,
                query.classification,
            )
            .await
    }
}
