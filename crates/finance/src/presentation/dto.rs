use crate::domain::chart_of_account::ChartOfAccount;
use crate::domain::trial_balance::TrialBalanceReport;
use bigdecimal::BigDecimal;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateChartOfAccountRequest {
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct UpdateChartOfAccountRequest {
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct ChartOfAccountResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub is_active: bool,
    pub parent_id: Option<Uuid>,
}
impl From<&ChartOfAccount> for ChartOfAccountResponse {
    fn from(c: &ChartOfAccount) -> Self {
        Self {
            id: c.id,
            code: c.code.clone(),
            name: c.name.clone(),
            account_type: c.account_type.clone(),
            is_active: c.is_active,
            parent_id: c.parent_id,
        }
    }
}

#[derive(Deserialize)]
pub struct CreatePaymentMethodRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdatePaymentMethodRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(serde::Serialize)]
pub struct PaymentMethodResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}
impl From<&crate::domain::payment_method::PaymentMethod> for PaymentMethodResponse {
    fn from(p: &crate::domain::payment_method::PaymentMethod) -> Self {
        Self {
            id: p.id,
            code: p.code.clone(),
            name: p.name.clone(),
            description: p.description.clone(),
            is_active: p.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateAccountMappingRequest {
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub description: Option<String>,
    pub store_id: Option<Uuid>,
}

#[derive(serde::Serialize)]
pub struct AccountMappingResponse {
    pub id: Uuid,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub description: Option<String>,
    pub store_id: Option<Uuid>,
    pub is_active: bool,
}
impl From<&crate::domain::account_mapping::AccountMapping> for AccountMappingResponse {
    fn from(m: &crate::domain::account_mapping::AccountMapping) -> Self {
        Self {
            id: m.id,
            from_account_id: m.from_account_id,
            to_account_id: m.to_account_id,
            description: m.description.clone(),
            store_id: m.store_id,
            is_active: m.is_active,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateJournalEntryRequest {
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: jiff::civil::Date,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}

#[derive(serde::Serialize)]
pub struct JournalEntryResponse {
    pub id: Uuid,
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: jiff::civil::Date,
    pub posted: bool,
    pub created_by: Option<Uuid>,
    pub posted_at: Option<jiff::Timestamp>,
    pub notes: Option<String>,
}
impl From<&crate::domain::journal_entry::JournalEntry> for JournalEntryResponse {
    fn from(j: &crate::domain::journal_entry::JournalEntry) -> Self {
        Self {
            id: j.id,
            reference_number: j.reference_number.clone(),
            description: j.description.clone(),
            entry_date: j.entry_date,
            posted: j.posted,
            created_by: j.created_by,
            posted_at: j.posted_at,
            notes: j.notes.clone(),
        }
    }
}

#[derive(Deserialize)]
pub struct CreateJournalEntryLineRequest {
    pub journal_entry_id: Uuid,
    pub account_id: Uuid,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub description: Option<String>,
    pub line_order: Option<i32>,
}

#[derive(serde::Serialize)]
pub struct JournalEntryLineResponse {
    pub id: Uuid,
    pub journal_entry_id: Uuid,
    pub account_id: Uuid,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub description: Option<String>,
    pub line_order: i32,
}
impl From<&crate::domain::journal_entry_line::JournalEntryLine> for JournalEntryLineResponse {
    fn from(l: &crate::domain::journal_entry_line::JournalEntryLine) -> Self {
        Self {
            id: l.id,
            journal_entry_id: l.journal_entry_id,
            account_id: l.account_id,
            debit: l.debit.clone(),
            credit: l.credit.clone(),
            description: l.description.clone(),
            line_order: l.line_order,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateFinancialReportSnapshotRequest {
    pub report_type: String,
    pub period_start: jiff::civil::Date,
    pub period_end: jiff::civil::Date,
    pub generated_by: Option<Uuid>,
    pub data: serde_json::Value,
}

#[derive(serde::Serialize)]
pub struct FinancialReportSnapshotResponse {
    pub id: Uuid,
    pub report_type: String,
    pub period_start: jiff::civil::Date,
    pub period_end: jiff::civil::Date,
    pub generated_by: Option<Uuid>,
    pub generated_at: jiff::Timestamp,
    pub data: serde_json::Value,
}
impl From<&crate::domain::financial_report_snapshot::FinancialReportSnapshot>
    for FinancialReportSnapshotResponse
{
    fn from(s: &crate::domain::financial_report_snapshot::FinancialReportSnapshot) -> Self {
        Self {
            id: s.id,
            report_type: s.report_type.clone(),
            period_start: s.period_start,
            period_end: s.period_end,
            generated_by: s.generated_by,
            generated_at: s.generated_at,
            data: s.data.clone(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct TrialBalanceItemResponse {
    pub account_id: uuid::Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub debit: String,
    pub credit: String,
}

#[derive(serde::Serialize)]
pub struct TrialBalanceResponse {
    pub start_date: String,
    pub end_date: String,
    pub items: Vec<TrialBalanceItemResponse>,
    pub total_debit: String,
    pub total_credit: String,
}

impl From<&TrialBalanceReport> for TrialBalanceResponse {
    fn from(r: &TrialBalanceReport) -> Self {
        Self {
            start_date: r.start_date.to_string(),
            end_date: r.end_date.to_string(),
            items: r
                .items
                .iter()
                .map(|i| TrialBalanceItemResponse {
                    account_id: i.account_id,
                    code: i.code.clone(),
                    name: i.name.clone(),
                    account_type: i.account_type.clone(),
                    debit: i.debit.to_string(),
                    credit: i.credit.to_string(),
                })
                .collect(),
            total_debit: r.total_debit.to_string(),
            total_credit: r.total_credit.to_string(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct GeneralLedgerLineResponse {
    pub entry_date: String,
    pub reference_number: String,
    pub description: String,
    pub debit: String,
    pub credit: String,
    pub running_balance: String,
}

#[derive(serde::Serialize)]
pub struct GeneralLedgerResponse {
    pub account_id: uuid::Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: String,
    pub start_date: String,
    pub end_date: String,
    pub beginning_balance: String,
    pub total_debit: String,
    pub total_credit: String,
    pub ending_balance: String,
    pub entries: Vec<GeneralLedgerLineResponse>,
}

impl From<&crate::domain::financial_report::GeneralLedgerReport> for GeneralLedgerResponse {
    fn from(r: &crate::domain::financial_report::GeneralLedgerReport) -> Self {
        Self {
            account_id: r.account_id,
            account_code: r.account_code.clone(),
            account_name: r.account_name.clone(),
            account_type: r.account_type.clone(),
            start_date: r.start_date.to_string(),
            end_date: r.end_date.to_string(),
            beginning_balance: r.beginning_balance.to_string(),
            total_debit: r.total_debit.to_string(),
            total_credit: r.total_credit.to_string(),
            ending_balance: r.ending_balance.to_string(),
            entries: r
                .entries
                .iter()
                .map(|e| GeneralLedgerLineResponse {
                    entry_date: e.entry_date.to_string(),
                    reference_number: e.reference_number.clone(),
                    description: e.description.clone(),
                    debit: e.debit.to_string(),
                    credit: e.credit.to_string(),
                    running_balance: e.running_balance.to_string(),
                })
                .collect(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct AccountSummaryItemResponse {
    pub account_id: uuid::Uuid,
    pub account_code: String,
    pub account_name: String,
    pub amount: String,
}

#[derive(serde::Serialize)]
pub struct ProfitAndLossResponse {
    pub start_date: String,
    pub end_date: String,
    pub revenues: Vec<AccountSummaryItemResponse>,
    pub total_revenue: String,
    pub expenses: Vec<AccountSummaryItemResponse>,
    pub total_expense: String,
    pub net_profit: String,
}

impl From<&crate::domain::financial_report::ProfitAndLossReport> for ProfitAndLossResponse {
    fn from(r: &crate::domain::financial_report::ProfitAndLossReport) -> Self {
        let map = |items: &[crate::domain::financial_report::AccountSummaryItem]| {
            items
                .iter()
                .map(|i| AccountSummaryItemResponse {
                    account_id: i.account_id,
                    account_code: i.account_code.clone(),
                    account_name: i.account_name.clone(),
                    amount: i.amount.to_string(),
                })
                .collect()
        };
        Self {
            start_date: r.start_date.to_string(),
            end_date: r.end_date.to_string(),
            revenues: map(&r.revenues),
            total_revenue: r.total_revenue.to_string(),
            expenses: map(&r.expenses),
            total_expense: r.total_expense.to_string(),
            net_profit: r.net_profit.to_string(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct BalanceSheetSectionResponse {
    pub title: String,
    pub items: Vec<AccountSummaryItemResponse>,
    pub total_amount: String,
}

#[derive(serde::Serialize)]
pub struct BalanceSheetResponse {
    pub as_of_date: String,
    pub assets: BalanceSheetSectionResponse,
    pub liabilities: BalanceSheetSectionResponse,
    pub equity: BalanceSheetSectionResponse,
    pub total_assets: String,
    pub total_liabilities: String,
    pub total_equity: String,
    pub current_period_net_income: String,
    pub is_balanced: bool,
}

impl From<&crate::domain::financial_report::BalanceSheetReport> for BalanceSheetResponse {
    fn from(r: &crate::domain::financial_report::BalanceSheetReport) -> Self {
        let map_section = |s: &crate::domain::financial_report::BalanceSheetSection| {
            BalanceSheetSectionResponse {
                title: s.title.clone(),
                items: s
                    .items
                    .iter()
                    .map(|i| AccountSummaryItemResponse {
                        account_id: i.account_id,
                        account_code: i.account_code.clone(),
                        account_name: i.account_name.clone(),
                        amount: i.amount.to_string(),
                    })
                    .collect(),
                total_amount: s.total_amount.to_string(),
            }
        };
        Self {
            as_of_date: r.as_of_date.to_string(),
            assets: map_section(&r.assets),
            liabilities: map_section(&r.liabilities),
            equity: map_section(&r.equity),
            total_assets: r.total_assets.to_string(),
            total_liabilities: r.total_liabilities.to_string(),
            total_equity: r.total_equity.to_string(),
            current_period_net_income: r.current_period_net_income.to_string(),
            is_balanced: r.is_balanced,
        }
    }
}
