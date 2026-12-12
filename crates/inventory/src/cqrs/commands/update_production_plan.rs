use crate::{
    domain::production_plan::ProductionPlan,
    ports::production_plan_repository::ProductionPlanRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateProductionPlanCommand {
    pub id: Uuid,
    pub produce_qty: Option<BigDecimal>,
    pub is_selected: Option<bool>,
}

pub struct UpdateProductionPlanHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> UpdateProductionPlanHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateProductionPlanCommand,
    ) -> Result<ProductionPlan, AppError> {
        let mut plan = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("rencana produksi tidak ditemukan"))?;
        if let Some(qty) = cmd.produce_qty {
            plan.set_produce_qty(qty)
                .map_err(|e| AppError::conflict(e.to_string()))?;
        }
        if let Some(sel) = cmd.is_selected {
            plan.is_selected = sel;
            plan.updated_at = jiff::Timestamp::now();
        }
        self.repo.update(&plan).await?;
        Ok(plan)
    }
}
