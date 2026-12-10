use crate::{
    domain::financial_report::GeneralLedgerReport,
    ports::financial_report_repository::FinancialReportRepository,
};
use jiff::civil::Date as CivilDate;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetGeneralLedgerQuery {
    pub account_id: Uuid,
    pub start_date: CivilDate,
    pub end_date: CivilDate,
}

pub struct GetGeneralLedgerHandler<'a> {
    repo: &'a dyn FinancialReportRepository,
}

impl<'a> GetGeneralLedgerHandler<'a> {
    pub fn new(repo: &'a dyn FinancialReportRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetGeneralLedgerQuery,
    ) -> Result<GeneralLedgerReport, AppError> {
        self.repo
            .general_ledger(query.account_id, query.start_date, query.end_date)
            .await
    }
}
