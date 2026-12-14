use crate::{
    domain::pos_report::{PosSessionZReport, summarize_session},
    ports::{
        pos_invoice_repository::PosInvoiceRepository,
        pos_register_repository::PosRegisterRepository, pos_return_repository::PosReturnRepository,
        pos_session_repository::PosSessionRepository,
    },
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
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
        let summary = summarize_session(&invoices, &returns);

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
            total_cash_sales: summary.total_cash_sales,
            total_non_cash_sales: summary.total_non_cash_sales,
            total_discounts: summary.total_discounts,
            total_tax: summary.total_tax,
            total_refunds: summary.total_refunds,
            gross_sales: summary.gross_sales,
            net_sales: summary.net_sales,
            total_transactions: summary.total_transactions,
            expected_ending_cash: session.expected_cash,
            actual_ending_cash,
            cash_difference,
            status: session.status.as_str().to_string(),
            payments: summary.payments,
        })
    }
}
