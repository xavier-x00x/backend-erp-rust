use crate::{
    domain::purchase_invoice::PurchaseInvoice,
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct PayPurchaseInvoiceCommand {
    pub id: Uuid,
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

        invoice
            .pay(Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.repo.pay(&invoice).await?;

        Ok(invoice)
    }
}
