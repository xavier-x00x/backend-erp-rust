use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::ports::financial_report_snapshot_repository::FinancialReportSnapshotRepository;
use jiff::civil::Date as CivilDate;
use serde_json::Value;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateFinancialReportSnapshotCommand {
    pub report_type: String,
    pub period_start: CivilDate,
    pub period_end: CivilDate,
    pub generated_by: Option<Uuid>,
    pub data: Value,
}
pub struct CreateFinancialReportSnapshotHandler<'a> {
    repo: &'a dyn FinancialReportSnapshotRepository,
}
impl<'a> CreateFinancialReportSnapshotHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportSnapshotRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateFinancialReportSnapshotCommand,
    ) -> Result<FinancialReportSnapshot, AppError> {
        let item = FinancialReportSnapshot::new(
            cmd.report_type,
            cmd.period_start,
            cmd.period_end,
            cmd.generated_by,
            cmd.data,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
