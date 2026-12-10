use crate::domain::financial_report::{
    BalanceSheetReport, GeneralLedgerReport, ProfitAndLossReport,
};
use crate::domain::trial_balance::TrialBalanceReport;
use jiff::civil::Date as CivilDate;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait FinancialReportRepository: Send + Sync {
    async fn trial_balance(
        &self,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<TrialBalanceReport, AppError>;

    async fn general_ledger(
        &self,
        account_id: Uuid,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<GeneralLedgerReport, AppError>;

    async fn profit_and_loss(
        &self,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<ProfitAndLossReport, AppError>;

    async fn balance_sheet(&self, as_of_date: CivilDate) -> Result<BalanceSheetReport, AppError>;
}
