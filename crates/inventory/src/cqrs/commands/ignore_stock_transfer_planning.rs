use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct IgnoreStockTransferPlanningCommand {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
}

pub struct IgnoreStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> IgnoreStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: IgnoreStockTransferPlanningCommand,
    ) -> Result<StockTransferPlanning, AppError> {
        let mut plan = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("rencana mutasi DC tidak ditemukan"))?;
        plan.ignore(cmd.user_id, Timestamp::now())
            .map_err(|e| AppError::conflict(e.to_string()))?;
        self.repo.update(&plan).await?;
        Ok(plan)
    }
}
