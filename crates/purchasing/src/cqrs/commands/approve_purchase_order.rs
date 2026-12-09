use crate::{
    domain::purchase_order::PurchaseOrder,
    ports::purchase_order_repository::PurchaseOrderRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct ApprovePurchaseOrderCommand {
    pub id: Uuid,
}

pub struct ApprovePurchaseOrderHandler<'a> {
    repo: &'a dyn PurchaseOrderRepository,
}

impl<'a> ApprovePurchaseOrderHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: ApprovePurchaseOrderCommand,
    ) -> Result<PurchaseOrder, AppError> {
        let mut order = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("purchase order tidak ditemukan"))?;

        order
            .approve(Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.repo.approve(&order).await?;

        Ok(order)
    }
}
