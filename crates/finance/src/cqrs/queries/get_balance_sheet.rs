use crate::{
    domain::financial_report::BalanceSheetReport,
    ports::financial_report_repository::FinancialReportRepository,
};
use jiff::civil::Date as CivilDate;
use shared::error::AppError;

pub struct GetBalanceSheetQuery {
    pub as_of_date: CivilDate,
}

pub struct GetBalanceSheetHandler<'a> {
    repo: &'a dyn FinancialReportRepository,
}

impl<'a> GetBalanceSheetHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetBalanceSheetQuery,
    ) -> Result<BalanceSheetReport, AppError> {
        self.repo.balance_sheet(query.as_of_date).await
    }
}
