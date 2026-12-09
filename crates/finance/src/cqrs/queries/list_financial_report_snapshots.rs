use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::ports::financial_report_snapshot_repository::FinancialReportSnapshotRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListFinancialReportSnapshotsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListFinancialReportSnapshotsHandler<'a> {
    repo: &'a dyn FinancialReportSnapshotRepository,
}
impl<'a> ListFinancialReportSnapshotsHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportSnapshotRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListFinancialReportSnapshotsQuery,
    ) -> Result<Vec<FinancialReportSnapshot>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
