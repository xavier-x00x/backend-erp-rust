use crate::{
    domain::{
        inventory_report::UnfulfilledTransferReport, report_filter::UnfulfilledTransferFilter,
    },
    ports::inventory_report_repository::InventoryReportRepository,
};
use shared::error::AppError;

pub struct GetUnfulfilledTransfersQuery(pub UnfulfilledTransferFilter);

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
        self.repo.get_unfulfilled_transfers(&query.0).await
    }
}
