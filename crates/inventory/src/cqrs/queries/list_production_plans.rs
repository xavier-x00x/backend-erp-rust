use crate::{
    domain::{production_plan::ProductionPlan, report_filter::DocumentListFilter},
    ports::production_plan_repository::ProductionPlanRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPendingProductionPlansQuery {
    pub warehouse_id: Option<Uuid>,
    pub work_center_id: Option<Uuid>,
}

pub struct GetPendingProductionPlansHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> GetPendingProductionPlansHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPendingProductionPlansQuery,
    ) -> Result<Vec<ProductionPlan>, AppError> {
        self.repo
            .find_pending(query.warehouse_id, query.work_center_id)
            .await
    }
}

pub struct GetAllProductionPlansQuery(pub DocumentListFilter);

pub struct GetAllProductionPlansHandler<'a> {
    repo: &'a dyn ProductionPlanRepository,
}

impl<'a> GetAllProductionPlansHandler<'a> {
    pub fn new(repo: &'a dyn ProductionPlanRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetAllProductionPlansQuery,
    ) -> Result<(Vec<ProductionPlan>, u64), AppError> {
        self.repo.find_all_filtered(&query.0).await
    }
}
