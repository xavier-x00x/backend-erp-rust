use crate::{
    domain::stock_transfer_planning::StockTransferPlanning,
    ports::stock_transfer_planning_repository::StockTransferPlanningRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPendingStockTransferPlanningsQuery {
    pub store_id: Option<Uuid>,
    pub source_warehouse_id: Option<Uuid>,
}

pub struct GetPendingStockTransferPlanningsHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> GetPendingStockTransferPlanningsHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPendingStockTransferPlanningsQuery,
    ) -> Result<Vec<StockTransferPlanning>, AppError> {
        self.repo
            .find_pending(query.store_id, query.source_warehouse_id)
            .await
    }
}

pub struct GetAllStockTransferPlanningsQuery;

pub struct GetAllStockTransferPlanningsHandler<'a> {
    repo: &'a dyn StockTransferPlanningRepository,
}

impl<'a> GetAllStockTransferPlanningsHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        _query: GetAllStockTransferPlanningsQuery,
    ) -> Result<Vec<StockTransferPlanning>, AppError> {
        self.repo.find_all().await
    }
}
