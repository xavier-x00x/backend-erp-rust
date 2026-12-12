use crate::domain::production_plan::{ProductionPlan, ProductionPlanningData};
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ProductionPlanRepository: Send + Sync {
    async fn find_planning_data(
        &self,
        warehouse_id: Uuid,
    ) -> Result<Vec<ProductionPlanningData>, AppError>;
    async fn save(&self, plan: &ProductionPlan) -> Result<(), AppError>;
    async fn save_batch(&self, plans: &[ProductionPlan]) -> Result<(), AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionPlan>, AppError>;
    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<ProductionPlan>, AppError>;
    async fn find_pending(
        &self,
        warehouse_id: Option<Uuid>,
        work_center_id: Option<Uuid>,
    ) -> Result<Vec<ProductionPlan>, AppError>;
    async fn find_all(&self) -> Result<Vec<ProductionPlan>, AppError>;
    async fn update(&self, plan: &ProductionPlan) -> Result<(), AppError>;
    async fn update_batch(&self, plans: &[ProductionPlan]) -> Result<(), AppError>;
    async fn delete_by_date(&self, warehouse_id: Uuid, date: &str) -> Result<(), AppError>;
}
