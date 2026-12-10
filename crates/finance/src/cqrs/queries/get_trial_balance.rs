use crate::{
    domain::trial_balance::TrialBalanceReport,
    ports::financial_report_repository::FinancialReportRepository,
};
use jiff::civil::Date as CivilDate;
use shared::error::AppError;

pub struct GetTrialBalanceQuery {
    pub start_date: CivilDate,
    pub end_date: CivilDate,
}

pub struct GetTrialBalanceHandler<'a> {
    repo: &'a dyn FinancialReportRepository,
}

impl<'a> GetTrialBalanceHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetTrialBalanceQuery,
    ) -> Result<TrialBalanceReport, AppError> {
        self.repo
            .trial_balance(query.start_date, query.end_date)
            .await
    }
}
