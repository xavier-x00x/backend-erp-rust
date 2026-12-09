use crate::domain::purchase_order_item::PurchaseOrderItem;
use crate::ports::purchase_order_item_repository::PurchaseOrderItemRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPurchaseOrderItemQuery {
    pub id: Uuid,
}

pub struct GetPurchaseOrderItemHandler<'a> {
    repo: &'a dyn PurchaseOrderItemRepository,
}

impl<'a> GetPurchaseOrderItemHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPurchaseOrderItemQuery,
    ) -> Result<PurchaseOrderItem, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("baris purchase order tidak ditemukan"))
    }
}
