use crate::{domain::promotion_condition::PromotionCondition, ports::PromotionConditionRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct ListPromotionConditionsQuery {
    pub promotion_id: Uuid,
}

pub struct ListPromotionConditionsHandler<'a> {
    repo: &'a dyn PromotionConditionRepository,
}

impl<'a> ListPromotionConditionsHandler<'a> {
    pub fn new(repo: &'a dyn PromotionConditionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPromotionConditionsQuery,
    ) -> Result<Vec<PromotionCondition>, AppError> {
        self.repo.list_by_promotion(query.promotion_id).await
    }
}
