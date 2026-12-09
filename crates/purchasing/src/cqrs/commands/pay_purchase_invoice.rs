use crate::{
    domain::purchase_invoice::{PurchaseInvoice, PurchaseInvoiceError},
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct PayPurchaseInvoiceCommand {
    pub id: Uuid,
    pub amount: Option<BigDecimal>,
}

pub struct PayPurchaseInvoiceHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> PayPurchaseInvoiceHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: PayPurchaseInvoiceCommand,
    ) -> Result<PurchaseInvoice, AppError> {
        let mut invoice = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("tagihan supplier tidak ditemukan"))?;

        self.repo.ensure_three_way_match(&invoice).await?;

        let amount = match cmd.amount {
            Some(amount) => amount,
            None => invoice.total_amount.clone() - invoice.paid_amount.clone(),
        };

        invoice
            .pay(amount.clone(), Timestamp::now())
            .map_err(|err| match err {
                PurchaseInvoiceError::SudahDibayar => AppError::conflict(err.to_string()),
                _ => AppError::validation(err.to_string()),
            })?;

        self.repo.pay(&invoice, &amount).await?;

        Ok(invoice)
    }
}
