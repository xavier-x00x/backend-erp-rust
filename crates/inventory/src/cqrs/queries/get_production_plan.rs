use crate::{
    domain::production_plan::ProductionPlan,
    ports::production_plan_repository::ProductionPlanRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetProductionPlanQuery {
    pub id: Uuid,
}

pub struct GetProductionPlanHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> GetProductionPlanHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetProductionPlanQuery,
    ) -> Result<Option<ProductionPlan>, AppError> {
        self.repo.find_by_id(query.id).await
    }
}
