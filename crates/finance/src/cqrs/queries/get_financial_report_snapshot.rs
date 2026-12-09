use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::ports::financial_report_snapshot_repository::FinancialReportSnapshotRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetFinancialReportSnapshotQuery {
    pub id: Uuid,
}
pub struct GetFinancialReportSnapshotHandler<'a> {
    repo: &'a dyn FinancialReportSnapshotRepository,
}
impl<'a> GetFinancialReportSnapshotHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportSnapshotRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: GetFinancialReportSnapshotQuery,
    ) -> Result<FinancialReportSnapshot, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("snapshot laporan keuangan tidak ditemukan"))
    }
}
