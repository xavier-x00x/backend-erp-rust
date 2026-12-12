use crate::{
    domain::inventory_report::UnfulfilledTransferReport,
    ports::inventory_report_repository::InventoryReportRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetUnfulfilledTransfersQuery {
    pub source_warehouse_id: Option<Uuid>,
    pub destination_warehouse_id: Option<Uuid>,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
}

pub struct GetUnfulfilledTransfersHandler<'a> {
    repo: &'a dyn InventoryReportRepository,
}

impl<'a> GetUnfulfilledTransfersHandler<'a> {
    pub fn new(repo: &'a dyn InventoryReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetUnfulfilledTransfersQuery,
    ) -> Result<UnfulfilledTransferReport, AppError> {
        self.repo
            .get_unfulfilled_transfers(
                query.source_warehouse_id,
                query.destination_warehouse_id,
                query.start_date,
                query.end_date,
            )
            .await
    }
}
