use crate::{
    domain::purchase_order_planning::PurchaseOrderPlanning,
    ports::purchase_order_planning_repository::PurchaseOrderPlanningRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 50;

pub struct ListPlanningsQuery {
    pub store_id: Option<Uuid>,
    pub status: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPlanningsHandler<'a> {
    repo: &'a dyn PurchaseOrderPlanningRepository,
}

impl<'a> ListPlanningsHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderPlanningRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPlanningsQuery,
    ) -> Result<Vec<PurchaseOrderPlanning>, AppError> {
        self.repo
            .list(
                query.store_id,
                query.status.as_deref(),
                query.limit,
                query.offset,
            )
            .await
    }
}
