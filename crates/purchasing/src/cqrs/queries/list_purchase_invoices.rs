use crate::domain::purchase_invoice::PurchaseInvoice;
use crate::ports::purchase_invoice_repository::PurchaseInvoiceRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPurchaseInvoicesQuery {
    pub purchase_order_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPurchaseInvoicesHandler<'a> {
    repo: &'a dyn PurchaseInvoiceRepository,
}

impl<'a> ListPurchaseInvoicesHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPurchaseInvoicesQuery,
    ) -> Result<Vec<PurchaseInvoice>, AppError> {
        self.repo
            .list(query.purchase_order_id, query.limit, query.offset)
            .await
    }
}
