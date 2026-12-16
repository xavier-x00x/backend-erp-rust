use crate::domain::account_mapping::AccountMapping;
use crate::domain::chart_of_account::ChartOfAccount;
use crate::domain::financial_report_snapshot::FinancialReportSnapshot;
use crate::domain::journal_entry::JournalEntry;
use crate::domain::journal_entry_line::JournalEntryLine;
use crate::domain::payment_method::PaymentMethod;
use crate::infrastructure::models::{
    AccountMappingRow, ChartOfAccountRow, FinancialReportSnapshotRow, JournalEntryLineRow,
    JournalEntryRow, PaymentMethodRow,
};
use shared::{
    error::AppError,
    time_conv::{sql_to_date, sql_to_ts},
};
use uuid::Uuid;

impl TryFrom<ChartOfAccountRow> for ChartOfAccount {
    type Error = AppError;
    fn try_from(row: ChartOfAccountRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id chart of account tidak valid"))
            })?,
            code: row.code,
            name: row.name,
            account_type: row.account_type,
            is_active: row.is_active,
            parent_id: row
                .parent_id
                .map(|v| Uuid::parse_str(&v))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("parent_id tidak valid")))?,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<PaymentMethodRow> for PaymentMethod {
    type Error = AppError;
    fn try_from(row: PaymentMethodRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id payment method tidak valid"))
            })?,
            code: row.code,
            name: row.name,
            description: row.description,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}

impl TryFrom<AccountMappingRow> for AccountMapping {
    type Error = AppError;
    fn try_from(row: AccountMappingRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id account mapping tidak valid"))
            })?,
            from_account_id: Uuid::parse_str(&row.from_account_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("from_account_id tidak valid")))?,
            to_account_id: Uuid::parse_str(&row.to_account_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("to_account_id tidak valid")))?,
            description: row.description,
            store_id: row
                .store_id
                .map(|v| Uuid::parse_str(&v))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("store_id tidak valid")))?,
            is_active: row.is_active,
            created_at: sql_to_ts(row.created_at)?,
        })
    }
}

impl TryFrom<FinancialReportSnapshotRow> for FinancialReportSnapshot {
    type Error = AppError;
    fn try_from(row: FinancialReportSnapshotRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id snapshot laporan tidak valid"))
            })?,
            report_type: row.report_type,
            period_start: sql_to_date(row.period_start)?,
            period_end: sql_to_date(row.period_end)?,
            generated_by: row
                .generated_by
                .map(|v| Uuid::parse_str(&v))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("generated_by tidak valid")))?,
            generated_at: sql_to_ts(row.generated_at)?,
            data: row.data,
        })
    }
}

impl TryFrom<JournalEntryLineRow> for JournalEntryLine {
    type Error = AppError;
    fn try_from(row: JournalEntryLineRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id).map_err(|_| {
                AppError::Internal(anyhow::anyhow!("id journal entry line tidak valid"))
            })?,
            journal_entry_id: Uuid::parse_str(&row.journal_entry_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("journal_entry_id tidak valid")))?,
            account_id: Uuid::parse_str(&row.account_id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("account_id tidak valid")))?,
            debit: row.debit,
            credit: row.credit,
            description: row.description,
            line_order: row.line_order,
        })
    }
}

impl TryFrom<JournalEntryRow> for JournalEntry {
    type Error = AppError;
    fn try_from(row: JournalEntryRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Uuid::parse_str(&row.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id journal entry tidak valid")))?,
            reference_number: row.reference_number,
            description: row.description,
            entry_date: sql_to_date(row.entry_date)?,
            posted: row.posted,
            created_by: row
                .created_by
                .map(|v| Uuid::parse_str(&v))
                .transpose()
                .map_err(|_| AppError::Internal(anyhow::anyhow!("created_by tidak valid")))?,
            posted_at: row.posted_at.map(sql_to_ts).transpose()?,
            notes: row.notes,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
        })
    }
}
