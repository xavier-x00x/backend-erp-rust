use crate::{
    cqrs::commands::create_production_batch::{
        CreateProductionBatchCommand, CreateProductionBatchHandler,
    },
    domain::production_plan::ProductionPlan,
    ports::production_batch_repository::ProductionBatchRepository,
    ports::production_plan_repository::ProductionPlanRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct ApproveProductionPlanCommand {
    pub plan_ids: Vec<Uuid>,
    pub user_id: Option<Uuid>,
}

pub struct ApproveProductionPlanHandler<'a> {
    plan_repo: &'a dyn ProductionPlanRepository,
    batch_repo: &'a dyn ProductionBatchRepository,
}

impl<'a> ApproveProductionPlanHandler<'a> {
    pub fn new(
        plan_repo: &'a dyn ProductionPlanRepository,
        batch_repo: &'a dyn ProductionBatchRepository,
    ) -> Self {
        Self {
            plan_repo,
            batch_repo,
        }
    }

    pub async fn handle(&self, cmd: ApproveProductionPlanCommand) -> Result<Vec<Uuid>, AppError> {
        let plans = self.plan_repo.find_by_ids(&cmd.plan_ids).await?;
        if plans.is_empty() {
            return Err(AppError::not_found("rencana produksi tidak ditemukan"));
        }
        let pending: Vec<ProductionPlan> = plans
            .into_iter()
            .filter(|p| p.status == "PENDING")
            .collect();
        if pending.is_empty() {
            return Err(AppError::conflict(
                "tidak ada rencana produksi yang menunggu",
            ));
        }

        let create_handler = CreateProductionBatchHandler::new(self.batch_repo);
        let mut batch_ids = Vec::new();
        let mut updated = Vec::new();
        let now = Timestamp::now();

        for mut plan in pending {
            let batch = create_handler
                .handle(CreateProductionBatchCommand {
                    product_id: plan.product_id,
                    batch_number: format!("PB/{}", Uuid::now_v7()),
                    quantity_planned: {
                        use bigdecimal::ToPrimitive;
                        plan.produce_qty.to_i32().unwrap_or(0)
                    },
                    quantity_produced: 0,
                    start_date: Some(now),
                    end_date: None,
                    work_center_id: Some(plan.work_center_id),
                })
                .await?;
            plan.approve(cmd.user_id, batch.id, now)
                .map_err(|e| AppError::conflict(e.to_string()))?;
            self.plan_repo.update(&plan).await?;
            batch_ids.push(batch.id);
            updated.push(plan);
        }
        let _ = updated;
        Ok(batch_ids)
    }
}
