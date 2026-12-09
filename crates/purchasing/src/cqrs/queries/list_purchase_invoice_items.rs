use crate::domain::purchase_invoice_item::PurchaseInvoiceItem;
use crate::ports::purchase_invoice_item_repository::PurchaseInvoiceItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPurchaseInvoiceItemsQuery {
    pub purchase_invoice_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPurchaseInvoiceItemsHandler<'a> {
    repo: &'a dyn PurchaseInvoiceItemRepository,
}

impl<'a> ListPurchaseInvoiceItemsHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPurchaseInvoiceItemsQuery,
    ) -> Result<Vec<PurchaseInvoiceItem>, AppError> {
        self.repo
            .list(query.purchase_invoice_id, query.limit, query.offset)
            .await
    }
}
