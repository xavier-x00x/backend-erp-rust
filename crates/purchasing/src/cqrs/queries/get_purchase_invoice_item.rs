use crate::domain::purchase_invoice_item::PurchaseInvoiceItem;
use crate::ports::purchase_invoice_item_repository::PurchaseInvoiceItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPurchaseInvoiceItemQuery {
    pub id: Uuid,
}

pub struct GetPurchaseInvoiceItemHandler<'a> {
    repo: &'a dyn PurchaseInvoiceItemRepository,
}

impl<'a> GetPurchaseInvoiceItemHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPurchaseInvoiceItemQuery,
    ) -> Result<PurchaseInvoiceItem, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("baris tagihan supplier tidak ditemukan"))
    }
}
