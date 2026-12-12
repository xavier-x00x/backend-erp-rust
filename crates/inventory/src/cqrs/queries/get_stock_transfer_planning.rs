use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockTransferPlanningQuery {
    pub id: Uuid,
}

pub struct GetStockTransferPlanningHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> GetStockTransferPlanningHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetStockTransferPlanningQuery,
    ) -> Result<Option<StockTransferPlanning>, AppError> {
        self.repo.find_by_id(query.id).await
    }
}
