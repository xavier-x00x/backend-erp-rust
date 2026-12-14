use crate::{
    domain::pos_report::{PosPaymentSummary, PosSessionZReport},
    ports::{
        pos_invoice_repository::PosInvoiceRepository,
        pos_register_repository::PosRegisterRepository, pos_return_repository::PosReturnRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
use std::collections::BTreeMap;
use uuid::Uuid;

pub struct GetPosSessionZReportQuery {
    pub session_id: Uuid,
}

pub struct GetPosSessionZReportHandler<'a> {
    session_repo: &'a dyn PosSessionRepository,
    invoice_repo: &'a dyn PosInvoiceRepository,
    return_repo: &'a dyn PosReturnRepository,
    register_repo: &'a dyn PosRegisterRepository,
}

impl<'a> GetPosSessionZReportHandler<'a> {
    pub fn new(
        session_repo: &'a dyn PosSessionRepository,
        invoice_repo: &'a dyn PosInvoiceRepository,
        return_repo: &'a dyn PosReturnRepository,
        register_repo: &'a dyn PosRegisterRepository,
    ) -> Self {
        Self {
            session_repo,
            invoice_repo,
            return_repo,
            register_repo,
        }
    }

    pub async fn handle(
        &self,
        query: GetPosSessionZReportQuery,
    ) -> Result<PosSessionZReport, AppError> {
        let session = self
            .session_repo
            .find_by_id(query.session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi kasir tidak ditemukan"))?;

        let register_code = self
            .register_repo
            .find_by_id(session.pos_register_id)
            .await?
            .map(|r| r.code)
            .unwrap_or_default();

        let invoices = self.invoice_repo.list_by_session(session.id).await?;
        let returns = self.return_repo.list_by_session(session.id).await?;

        let mut total_cash_sales = BigDecimal::from(0);
        let mut total_non_cash_sales = BigDecimal::from(0);
        let mut total_discounts = BigDecimal::from(0);
        let mut total_tax = BigDecimal::from(0);
        let mut gross_sales = BigDecimal::from(0);
        let mut net_sales = BigDecimal::from(0);
        let mut total_transactions: i64 = 0;
        let mut payment_map: BTreeMap<String, (BigDecimal, i64)> = BTreeMap::new();

        for invoice in &invoices {
            if invoice.status == crate::domain::pos_invoice::STATUS_VOID {
                continue;
            }
            gross_sales += invoice.subtotal.clone();
            net_sales += invoice.total_amount.clone();
            total_discounts += invoice.discount_amount.clone();
            total_tax += invoice.tax_amount.clone();
            total_transactions += 1;

            if invoice.is_cash() {
                total_cash_sales += invoice.total_amount.clone();
            } else {
                total_non_cash_sales += invoice.total_amount.clone();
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

        let total_refunds: BigDecimal = returns.iter().map(|r| r.total_amount.clone()).sum();

        let mut payments = Vec::with_capacity(payment_map.len());
        for (method, (amount, count)) in payment_map {
            payments.push(PosPaymentSummary {
                payment_method: method,
                total_amount: amount,
                count,
            });
        }

        let generated_at = Timestamp::now();
        let closed_at = session.end_time.unwrap_or(generated_at);
        let actual_ending_cash = session
            .end_cash
            .clone()
            .unwrap_or_else(|| BigDecimal::from(0));
        let cash_difference = session
            .cash_difference
            .clone()
            .unwrap_or_else(|| BigDecimal::from(0));

        Ok(PosSessionZReport {
            session_id: session.id,
            register_id: session.pos_register_id,
            register_code,
            user_id: session.user_id,
            opened_at: session.start_time,
            generated_at,
            closed_at,
            starting_cash: session.start_cash,
            total_cash_sales,
            total_non_cash_sales,
            total_discounts,
            total_tax,
            total_refunds,
            gross_sales,
            net_sales,
            total_transactions,
            expected_ending_cash: session.expected_cash,
            actual_ending_cash,
            cash_difference,
            status: session.status.as_str().to_string(),
            payments,
        })
    }
}
