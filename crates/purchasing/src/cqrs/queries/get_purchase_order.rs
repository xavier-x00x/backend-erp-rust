use crate::domain::purchase_order::PurchaseOrder;
use crate::ports::purchase_order_repository::PurchaseOrderRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPurchaseOrderQuery {
    pub id: Uuid,
}

pub struct GetPurchaseOrderHandler<'a> {
    repo: &'a dyn PurchaseOrderRepository,
}

impl<'a> GetPurchaseOrderHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPurchaseOrderQuery) -> Result<PurchaseOrder, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("purchase order tidak ditemukan"))
    }
}
