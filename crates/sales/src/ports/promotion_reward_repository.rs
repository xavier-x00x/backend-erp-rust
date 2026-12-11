use crate::domain::promotion_reward::PromotionReward;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionRewardRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionReward>, AppError>;
    async fn list_by_promotion(&self, promotion_id: Uuid)
    -> Result<Vec<PromotionReward>, AppError>;
    async fn create(&self, reward: &PromotionReward) -> Result<(), AppError>;
    async fn update(&self, reward: &PromotionReward) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
