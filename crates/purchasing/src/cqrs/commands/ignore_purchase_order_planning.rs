use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct IgnorePlanningCommand {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
}

pub struct IgnorePlanningHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
}

impl<'a> IgnorePlanningHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: IgnorePlanningCommand,
    ) -> Result<PurchaseOrderPlanning, AppError> {
        let mut planning = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("perencanaan PO tidak ditemukan"))?;

        planning
            .ignore(cmd.user_id, Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.repo.update(&planning).await?;

        Ok(planning)
    }
}
