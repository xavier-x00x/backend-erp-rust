use crate::{
    domain::promotion_target_item::PromotionTargetItem, ports::PromotionTargetItemRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct ListPromotionTargetItemsQuery {
    pub promotion_id: Uuid,
}

pub struct ListPromotionTargetItemsHandler<'a> {
    repo: &'a dyn PromotionTargetItemRepository,
}

impl<'a> ListPromotionTargetItemsHandler<'a> {
    pub fn new(repo: &'a dyn PromotionTargetItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPromotionTargetItemsQuery,
    ) -> Result<Vec<PromotionTargetItem>, AppError> {
        self.repo.list_by_promotion(query.promotion_id).await
    }
}
