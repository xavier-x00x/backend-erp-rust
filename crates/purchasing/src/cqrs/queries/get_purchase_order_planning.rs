use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPlanningQuery {
    pub id: Uuid,
}

pub struct GetPlanningHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
}

impl<'a> GetPlanningHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPlanningQuery) -> Result<PurchaseOrderPlanning, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("perencanaan PO tidak ditemukan"))
    }
}
