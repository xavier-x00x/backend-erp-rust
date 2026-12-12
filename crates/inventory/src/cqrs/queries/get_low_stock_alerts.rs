use crate::{
    domain::inventory_report::LowStockAlertItem,
    ports::inventory_report_repository::InventoryReportRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetLowStockAlertsQuery {
    pub warehouse_id: Option<Uuid>,
    pub threshold: Option<BigDecimal>,
}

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
        self.repo
            .get_low_stock_alerts(query.warehouse_id, query.threshold)
            .await
    }
}
