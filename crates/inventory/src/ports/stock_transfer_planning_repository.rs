use crate::domain::stock_transfer_planning::{StockTransferPlanning, StockTransferPlanningData};
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockTransferPlanningRepository: Send + Sync {
    async fn find_planning_data(
        &self,
        store_id: Uuid,
    ) -> Result<Vec<StockTransferPlanningData>, AppError>;
    async fn save(&self, plan: &StockTransferPlanning) -> Result<(), AppError>;
    async fn save_batch(&self, plans: &[StockTransferPlanning]) -> Result<(), AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockTransferPlanning>, AppError>;
    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StockTransferPlanning>, AppError>;
    async fn find_pending(
        &self,
        store_id: Option<Uuid>,
        source_warehouse_id: Option<Uuid>,
    ) -> Result<Vec<StockTransferPlanning>, AppError>;
    async fn find_all(&self) -> Result<Vec<StockTransferPlanning>, AppError>;
    async fn update(&self, plan: &StockTransferPlanning) -> Result<(), AppError>;
    async fn update_batch(&self, plans: &[StockTransferPlanning]) -> Result<(), AppError>;
    async fn delete_by_date(&self, store_id: Uuid, date: &str) -> Result<(), AppError>;
}
