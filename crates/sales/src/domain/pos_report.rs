use crate::domain::pos_invoice::{PosInvoice, STATUS_VOID};
use crate::domain::pos_return::PosReturn;
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use std::collections::BTreeMap;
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

/// Rekap angka satu sesi kasir, dipakai X-report dan Z-report.
#[derive(Debug, Default)]
pub struct SessionSummary {
    pub total_cash_sales: BigDecimal,
    pub total_non_cash_sales: BigDecimal,
    pub total_discounts: BigDecimal,
    pub total_tax: BigDecimal,
    pub total_refunds: BigDecimal,
    pub gross_sales: BigDecimal,
    pub net_sales: BigDecimal,
    pub total_transactions: i64,
    pub payments: Vec<PosPaymentSummary>,
}

/// Jumlahkan invoice dan retur satu sesi. Invoice berstatus VOID dilewati.
pub fn summarize_session(invoices: &[PosInvoice], returns: &[PosReturn]) -> SessionSummary {
    let mut summary = SessionSummary::default();
    let mut payment_map: BTreeMap<String, (BigDecimal, i64)> = BTreeMap::new();

    for invoice in invoices {
        if invoice.status == STATUS_VOID {
            continue;
        }

        summary.gross_sales += invoice.subtotal.clone();
        summary.net_sales += invoice.total_amount.clone();
        summary.total_discounts += invoice.discount_amount.clone();
        summary.total_tax += invoice.tax_amount.clone();
        summary.total_transactions += 1;

        if invoice.is_cash() {
            summary.total_cash_sales += invoice.total_amount.clone();
        } else {
            summary.total_non_cash_sales += invoice.total_amount.clone();
        }

        let method = invoice
            .payment_method
            .clone()
            .unwrap_or_else(|| "CASH".to_string());
        let entry = payment_map
            .entry(method)
            .or_insert((BigDecimal::from(0), 0));
        entry.0 += invoice.total_amount.clone();
        entry.1 += 1;
    }

    summary.total_refunds = returns.iter().map(|retur| retur.total_amount.clone()).sum();
    summary.payments = payment_map
        .into_iter()
        .map(
            |(payment_method, (total_amount, count))| PosPaymentSummary {
                payment_method,
                total_amount,
                count,
            },
        )
        .collect();

    summary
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
