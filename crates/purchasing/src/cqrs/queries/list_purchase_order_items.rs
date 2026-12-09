use crate::domain::purchase_order_item::PurchaseOrderItem;
use crate::ports::purchase_order_item_repository::PurchaseOrderItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPurchaseOrderItemsQuery {
    pub purchase_order_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPurchaseOrderItemsHandler<'a> {
    repo: &'a dyn PurchaseOrderItemRepository,
}

impl<'a> ListPurchaseOrderItemsHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPurchaseOrderItemsQuery,
    ) -> Result<Vec<PurchaseOrderItem>, AppError> {
        self.repo
            .list(query.purchase_order_id, query.limit, query.offset)
            .await
    }
}
