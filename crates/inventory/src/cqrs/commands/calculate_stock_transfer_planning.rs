use crate::ports::stock_transfer_planning_repository::StockTransferPlanningRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CalculateStockTransferPlanningCommand {
    pub store_id: Uuid,
    pub date: Option<String>,
    pub force_recal: bool,
}

pub struct CalculateStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> CalculateStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CalculateStockTransferPlanningCommand) -> Result<(), AppError> {
        if cmd.force_recal {
            let date_str = cmd.date.clone().unwrap_or_default();
            if !date_str.is_empty() {
                let _ = self.repo.delete_by_date(cmd.store_id, &date_str).await;
            }
        }
        Ok(())
    }
}
