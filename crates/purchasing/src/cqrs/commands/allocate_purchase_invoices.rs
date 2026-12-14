use crate::{
    domain::purchase_invoice::{PurchaseInvoice, PurchaseInvoiceError},
    ports::purchase_invoice_repository::PurchaseInvoiceRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct PurchaseInvoiceAllocation {
    pub invoice_id: Uuid,
    pub amount: BigDecimal,
}

pub struct AllocatePurchaseInvoicesCommand {
    pub allocations: Vec<PurchaseInvoiceAllocation>,
}

pub struct AllocatePurchaseInvoicesHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> AllocatePurchaseInvoicesHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: AllocatePurchaseInvoicesCommand,
    ) -> Result<Vec<PurchaseInvoice>, AppError> {
        if cmd.allocations.is_empty() {
            return Err(AppError::validation("alokasi pembayaran kosong"));
        }

        let mut prepared = Vec::with_capacity(cmd.allocations.len());
        for allocation in cmd.allocations {
            let mut invoice = self
                .repo
                .find_by_id(allocation.invoice_id)
                .await?
                .ok_or_else(|| AppError::not_found("tagihan supplier tidak ditemukan"))?;

            self.repo.ensure_three_way_match(&invoice).await?;

            invoice
                .pay(allocation.amount.clone(), Timestamp::now())
                .map_err(|err| match err {
                    PurchaseInvoiceError::SudahDibayar => AppError::conflict(err.to_string()),
                    _ => AppError::validation(err.to_string()),
                })?;

            prepared.push((invoice, allocation.amount));
        }

        self.repo.allocate(uow, &prepared).await?;

        Ok(prepared.into_iter().map(|(invoice, _)| invoice).collect())
    }
}
