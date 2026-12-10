//! Laporan trial balance (neraca saldo).

use bigdecimal::BigDecimal;
use jiff::civil::Date as CivilDate;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct TrialBalanceItem {
    pub account_id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrialBalanceReport {
    pub start_date: CivilDate,
    pub end_date: CivilDate,
    pub items: Vec<TrialBalanceItem>,
    pub total_debit: BigDecimal,
    pub total_credit: BigDecimal,
}
