use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait FinancialReportSnapshotRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<FinancialReportSnapshot>, AppError>;
    async fn list(&self, limit: u32, offset: u32)
    -> Result<Vec<FinancialReportSnapshot>, AppError>;
    async fn create(&self, item: &FinancialReportSnapshot) -> Result<(), AppError>;
}
