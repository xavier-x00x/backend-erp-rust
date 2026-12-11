use crate::{domain::promotion_reward::PromotionReward, ports::PromotionRewardRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPromotionRewardQuery {
    pub id: Uuid,
}

pub struct GetPromotionRewardHandler<'a> {
    repo: &'a dyn PromotionRewardRepository,
}

impl<'a> GetPromotionRewardHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRewardRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPromotionRewardQuery,
    ) -> Result<PromotionReward, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("hadiah promo tidak ditemukan"))
    }
}
