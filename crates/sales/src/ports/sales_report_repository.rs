use crate::domain::sales_report::SalesSummaryReport;
use jiff::civil::Date;
use shared::error::AppError;

#[async_trait::async_trait]
pub trait SalesReportRepository: Send + Sync {
    async fn summary(
        &self,
        start_date: Date,
        end_date: Date,
    ) -> Result<SalesSummaryReport, AppError>;
}
