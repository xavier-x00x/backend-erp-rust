use bigdecimal::BigDecimal;
use jiff::civil::Date as CivilDate;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct GeneralLedgerLine {
    pub entry_date: CivilDate,
    pub reference_number: String,
    pub description: String,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub running_balance: BigDecimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeneralLedgerReport {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: String,
    pub start_date: CivilDate,
    pub end_date: CivilDate,
    pub beginning_balance: BigDecimal,
    pub total_debit: BigDecimal,
    pub total_credit: BigDecimal,
    pub ending_balance: BigDecimal,
    pub entries: Vec<GeneralLedgerLine>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccountSummaryItem {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub amount: BigDecimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProfitAndLossReport {
    pub start_date: CivilDate,
    pub end_date: CivilDate,
    pub revenues: Vec<AccountSummaryItem>,
    pub total_revenue: BigDecimal,
    pub expenses: Vec<AccountSummaryItem>,
    pub total_expense: BigDecimal,
    pub net_profit: BigDecimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BalanceSheetSection {
    pub title: String,
    pub items: Vec<AccountSummaryItem>,
    pub total_amount: BigDecimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BalanceSheetReport {
    pub as_of_date: CivilDate,
    pub assets: BalanceSheetSection,
    pub liabilities: BalanceSheetSection,
    pub equity: BalanceSheetSection,
    pub total_assets: BigDecimal,
    pub total_liabilities: BigDecimal,
    pub total_equity: BigDecimal,
    pub current_period_net_income: BigDecimal,
    pub is_balanced: bool,
}
