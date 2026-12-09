use crate::domain::chart_of_account::ChartOfAccount;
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
}

#[derive(serde::Serialize)]
pub struct AccountMappingResponse {
    pub id: Uuid,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub description: Option<String>,
    pub is_active: bool,
}
impl From<&crate::domain::account_mapping::AccountMapping> for AccountMappingResponse {
    fn from(m: &crate::domain::account_mapping::AccountMapping) -> Self {
        Self {
            id: m.id,
            from_account_id: m.from_account_id,
            to_account_id: m.to_account_id,
            description: m.description.clone(),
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
