use crate::domain::purchase_order::PurchaseOrder;
use crate::ports::purchase_order_repository::PurchaseOrderRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPurchaseOrdersQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPurchaseOrdersHandler<'a> {
    repo: &'a dyn PurchaseOrderRepository,
}

impl<'a> ListPurchaseOrdersHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPurchaseOrdersQuery,
    ) -> Result<Vec<PurchaseOrder>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
