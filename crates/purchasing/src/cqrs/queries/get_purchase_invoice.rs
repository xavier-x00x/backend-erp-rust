use crate::domain::purchase_invoice::PurchaseInvoice;
use crate::ports::purchase_invoice_repository::PurchaseInvoiceRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPurchaseInvoiceQuery {
    pub id: Uuid,
}

pub struct GetPurchaseInvoiceHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> GetPurchaseInvoiceHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPurchaseInvoiceQuery,
    ) -> Result<PurchaseInvoice, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("tagihan supplier tidak ditemukan"))
    }
}
