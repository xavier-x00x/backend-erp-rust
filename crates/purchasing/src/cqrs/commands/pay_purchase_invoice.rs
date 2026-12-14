use crate::{
    domain::purchase_invoice::{PurchaseInvoice, PurchaseInvoiceError},
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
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
        uow: &mut UnitOfWork<'_>,
        cmd: PayPurchaseInvoiceCommand,
    ) -> Result<PurchaseInvoice, AppError> {
        let mut invoice = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("tagihan supplier tidak ditemukan"))?;

        self.repo.ensure_three_way_match(&invoice).await?;

        let unsettled = self
            .repo
            .unsettled_supplier_promotion_burdens(invoice.supplier_id)
            .await?;
        let credit: BigDecimal = unsettled.iter().map(|(_, burden)| burden.clone()).sum();
        let remaining = invoice.total_amount.clone() - invoice.paid_amount.clone();

        // Kredit supplier diterapkan penuh hanya jika masih muat dalam sisa
        // tagihan; bila tidak, tidak ada beban yang ditandai.
        let target_credit = match &cmd.amount {
            Some(amount) if amount.clone() + credit.clone() <= remaining => credit.clone(),
            Some(_) => BigDecimal::from(0),
            None if credit >= remaining => remaining.clone(),
            None => credit.clone(),
        };

        // Hanya beban utuh yang kumulatifnya muat dalam target_credit yang
        // dianggap diterapkan.
        let mut cumulative = BigDecimal::from(0);
        let mut applied_credit = BigDecimal::from(0);
        let mut settled_ids = Vec::new();
        for (id, burden) in &unsettled {
            if cumulative.clone() + burden.clone() <= target_credit {
                cumulative += burden.clone();
                applied_credit += burden.clone();
                settled_ids.push(*id);
            }
        }

        let cash_amount = match cmd.amount {
            Some(amount) => amount,
            None => remaining - applied_credit.clone(),
        };

        invoice
            .pay_with_supplier_credit(
                cash_amount.clone(),
                applied_credit.clone(),
                Timestamp::now(),
            )
            .map_err(|err| match err {
                PurchaseInvoiceError::SudahDibayar => AppError::conflict(err.to_string()),
                _ => AppError::validation(err.to_string()),
            })?;

        self.repo
            .pay(uow, &invoice, &cash_amount, &settled_ids)
            .await?;

        Ok(invoice)
    }
}
