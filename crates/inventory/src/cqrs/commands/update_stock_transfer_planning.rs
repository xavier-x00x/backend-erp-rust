use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateStockTransferPlanningCommand {
    pub id: Uuid,
    pub transfer_qty: Option<BigDecimal>,
    pub is_selected: Option<bool>,
}

pub struct UpdateStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> UpdateStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateStockTransferPlanningCommand,
    ) -> Result<StockTransferPlanning, AppError> {
        let mut plan = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("rencana mutasi DC tidak ditemukan"))?;
        if let Some(qty) = cmd.transfer_qty {
            plan.set_transfer_qty(qty)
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
