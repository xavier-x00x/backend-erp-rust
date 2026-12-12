use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct ApproveStockTransferPlanningCommand {
    pub plan_ids: Vec<Uuid>,
    pub user_id: Option<Uuid>,
}

pub struct ApproveStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> ApproveStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: ApproveStockTransferPlanningCommand,
    ) -> Result<Vec<Uuid>, AppError> {
        let plans = self.repo.find_by_ids(&cmd.plan_ids).await?;
        if plans.is_empty() {
            return Err(AppError::not_found("rencana mutasi DC tidak ditemukan"));
        }
        let pending: Vec<StockTransferPlanning> = plans
            .into_iter()
            .filter(|p| p.status == "PENDING")
            .collect();
        if pending.is_empty() {
            return Err(AppError::conflict(
                "tidak ada rencana mutasi DC yang menunggu",
            ));
        }
        let mut ids = Vec::new();
        let now = Timestamp::now();
        for mut plan in pending {
            plan.approve(cmd.user_id, Uuid::now_v7(), now)
                .map_err(|e| AppError::conflict(e.to_string()))?;
            // keep stock_transfer_id None? approve set it to provided id; we passed random. Reset to None to avoid FK.
            plan.stock_transfer_id = None;
            self.repo.update(&plan).await?;
            ids.push(plan.id);
        }
        Ok(ids)
    }
}
