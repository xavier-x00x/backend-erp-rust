use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdatePlanningCommand {
    pub id: Uuid,
    pub order_qty: BigDecimal,
}

pub struct UpdatePlanningHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
}

impl<'a> UpdatePlanningHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdatePlanningCommand,
    ) -> Result<PurchaseOrderPlanning, AppError> {
        let mut planning = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("perencanaan PO tidak ditemukan"))?;

        planning
            .set_order_qty(cmd.order_qty)
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.repo.update(&planning).await?;

        Ok(planning)
    }
}
