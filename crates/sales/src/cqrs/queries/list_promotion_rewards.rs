use crate::{domain::promotion_reward::PromotionReward, ports::PromotionRewardRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct ListPromotionRewardsQuery {
    pub promotion_id: Uuid,
}

pub struct ListPromotionRewardsHandler<'a> {
    repo: &'a dyn PromotionRewardRepository,
}

impl<'a> ListPromotionRewardsHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRewardRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPromotionRewardsQuery,
    ) -> Result<Vec<PromotionReward>, AppError> {
        self.repo.list_by_promotion(query.promotion_id).await
    }
}
