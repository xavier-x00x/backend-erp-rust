use bigdecimal::BigDecimal;
use jiff::Timestamp;
use uuid::Uuid;

/// Satu baris ringkasan per metode pembayaran pada Z-report.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PosPaymentSummary {
    pub payment_method: String,
    pub total_amount: BigDecimal,
    pub count: i64,
}

/// Z-report sesi kasir: rekap akhir shift.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PosSessionZReport {
    pub session_id: Uuid,
    pub register_id: Uuid,
    pub register_code: String,
    pub user_id: Uuid,
    pub opened_at: Timestamp,
    pub generated_at: Timestamp,
    pub closed_at: Timestamp,
    pub starting_cash: BigDecimal,
    pub total_cash_sales: BigDecimal,
    pub total_non_cash_sales: BigDecimal,
    pub total_discounts: BigDecimal,
    pub total_tax: BigDecimal,
    pub total_refunds: BigDecimal,
    pub gross_sales: BigDecimal,
    pub net_sales: BigDecimal,
    pub total_transactions: i64,
    pub expected_ending_cash: BigDecimal,
    pub actual_ending_cash: BigDecimal,
    pub cash_difference: BigDecimal,
    pub status: String,
    pub payments: Vec<PosPaymentSummary>,
}

/// X-report sesi kasir: rekap sementara saat sesi masih terbuka.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PosSessionXReport {
    pub session_id: Uuid,
    pub register_id: Uuid,
    pub register_code: String,
    pub user_id: Uuid,
    pub opened_at: Timestamp,
    pub generated_at: Timestamp,
    pub starting_cash: BigDecimal,
    pub total_cash_sales: BigDecimal,
    pub total_non_cash_sales: BigDecimal,
    pub total_discounts: BigDecimal,
    pub total_tax: BigDecimal,
    pub total_refunds: BigDecimal,
    pub gross_sales: BigDecimal,
    pub net_sales: BigDecimal,
    pub total_transactions: i64,
    pub expected_ending_cash: BigDecimal,
    pub payments: Vec<PosPaymentSummary>,
    pub status: String,
}
