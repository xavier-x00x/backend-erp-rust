use bigdecimal::BigDecimal;
use jiff::civil::Date;

/// Ringkasan penjualan pada rentang tanggal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SalesSummaryReport {
    pub start_date: Date,
    pub end_date: Date,
    pub total_sales: BigDecimal,
    pub total_tax: BigDecimal,
    pub total_refunds: BigDecimal,
    pub net_sales: BigDecimal,
    pub total_transactions: i64,
}
