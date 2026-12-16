use crate::{
    domain::purchase_order::PurchaseOrder,
    ports::{
        notification::NotificationService, purchase_order_repository::PurchaseOrderRepository,
    },
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct ApprovePurchaseOrderCommand {
    pub id: Uuid,
}

pub struct ApprovePurchaseOrderHandler<'a> {
    repo: &'a dyn PurchaseOrderRepository,
    notification_service: Option<&'a dyn NotificationService>,
}

impl<'a> ApprovePurchaseOrderHandler<'a> {
    pub fn new(
        repo: &'a dyn PurchaseOrderRepository,
        notification_service: Option<&'a dyn NotificationService>,
    ) -> Self {
        Self {
            repo,
            notification_service,
        }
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

        if let Some(notification_service) = self.notification_service {
            if let Err(err) = notification_service.queue_notification(order.id).await {
                tracing::warn!(
                    po_id = %order.id,
                    error = %err,
                    "notifikasi purchase order gagal; status ditandai FAILED"
                );
            }
            if let Ok(Some(updated)) = self.repo.find_by_id(order.id).await {
                order = updated;
            }
        }

        Ok(order)
    }
}
