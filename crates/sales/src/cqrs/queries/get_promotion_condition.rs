use crate::{domain::promotion_condition::PromotionCondition, ports::PromotionConditionRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPromotionConditionQuery {
    pub id: Uuid,
}

pub struct GetPromotionConditionHandler<'a> {
    repo: &'a dyn PromotionConditionRepository,
}

impl<'a> GetPromotionConditionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionConditionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPromotionConditionQuery,
    ) -> Result<PromotionCondition, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("syarat promo tidak ditemukan"))
    }
}
