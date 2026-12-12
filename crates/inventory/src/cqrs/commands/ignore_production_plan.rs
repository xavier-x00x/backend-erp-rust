use crate::{
    domain::production_plan::ProductionPlan,
    ports::production_plan_repository::ProductionPlanRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct IgnoreProductionPlanCommand {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
}

pub struct IgnoreProductionPlanHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> IgnoreProductionPlanHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: IgnoreProductionPlanCommand,
    ) -> Result<ProductionPlan, AppError> {
        let mut plan = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("rencana produksi tidak ditemukan"))?;
        plan.ignore(cmd.user_id, Timestamp::now())
            .map_err(|e| AppError::conflict(e.to_string()))?;
        self.repo.update(&plan).await?;
        Ok(plan)
    }
}
