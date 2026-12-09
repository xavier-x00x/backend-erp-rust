use jiff::Timestamp;
use jiff::civil::Date as CivilDate;
use serde_json::Value;
use uuid::Uuid;

const REPORT_TYPES: [&str; 4] = ["balance_sheet", "pnl", "trial_balance", "general_ledger"];

#[derive(Debug, Clone, PartialEq)]
pub struct FinancialReportSnapshot {
    pub id: Uuid,
    pub report_type: String,
    pub period_start: CivilDate,
    pub period_end: CivilDate,
    pub generated_by: Option<Uuid>,
    pub generated_at: Timestamp,
    pub data: Value,
}

impl FinancialReportSnapshot {
    pub fn new(
        report_type: impl Into<String>,
        period_start: CivilDate,
        period_end: CivilDate,
        generated_by: Option<Uuid>,
        data: Value,
    ) -> Result<Self, FinancialReportSnapshotError> {
        let report_type = report_type.into().trim().to_lowercase();
        if !REPORT_TYPES.contains(&report_type.as_str()) {
            return Err(FinancialReportSnapshotError::InvalidReportType);
        }
        if period_end < period_start {
            return Err(FinancialReportSnapshotError::InvalidPeriod);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            report_type,
            period_start,
            period_end,
            generated_by,
            generated_at: Timestamp::now(),
            data,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FinancialReportSnapshotError {
    #[error("jenis laporan tidak valid")]
    InvalidReportType,
    #[error("periode akhir tidak boleh sebelum periode awal")]
    InvalidPeriod,
}
