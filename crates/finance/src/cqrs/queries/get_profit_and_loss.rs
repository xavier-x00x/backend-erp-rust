use crate::{
    domain::financial_report::ProfitAndLossReport,
    ports::financial_report_repository::FinancialReportRepository,
};
use jiff::civil::Date as CivilDate;
use shared::error::AppError;

pub struct GetProfitAndLossQuery {
    pub start_date: CivilDate,
    pub end_date: CivilDate,
}

pub struct GetProfitAndLossHandler<'a> {
    repo: &'a dyn FinancialReportRepository,
}

impl<'a> GetProfitAndLossHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetProfitAndLossQuery,
    ) -> Result<ProfitAndLossReport, AppError> {
        self.repo
            .profit_and_loss(query.start_date, query.end_date)
            .await
    }
}
