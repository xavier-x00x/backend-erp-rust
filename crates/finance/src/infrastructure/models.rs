use sqlx::FromRow;
use time::PrimitiveDateTime;

#[derive(Debug, FromRow)]
pub struct ChartOfAccountRow {
    pub id: String,
    pub code: String,
    pub name: String,
    #[sqlx(rename = "type")]
    pub account_type: String,
    pub is_active: bool,
    pub parent_id: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct PaymentMethodRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct AccountMappingRow {
    pub id: String,
    pub from_account_id: String,
    pub to_account_id: String,
    pub description: Option<String>,
    pub store_id: Option<String>,
    pub is_active: bool,
    pub created_at: PrimitiveDateTime,
}

#[derive(Debug, FromRow)]
pub struct FinancialReportSnapshotRow {
    pub id: String,
    pub report_type: String,
    pub period_start: time::Date,
    pub period_end: time::Date,
    pub generated_by: Option<String>,
    pub generated_at: PrimitiveDateTime,
    pub data: serde_json::Value,
}

#[derive(Debug, FromRow)]
pub struct JournalEntryLineRow {
    pub id: String,
    pub journal_entry_id: String,
    pub account_id: String,
    pub debit: bigdecimal::BigDecimal,
    pub credit: bigdecimal::BigDecimal,
    pub description: Option<String>,
    pub line_order: i32,
}

#[derive(Debug, FromRow)]
pub struct JournalEntryRow {
    pub id: String,
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: time::Date,
    pub posted: bool,
    pub created_by: Option<String>,
    pub posted_at: Option<PrimitiveDateTime>,
    pub notes: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}
