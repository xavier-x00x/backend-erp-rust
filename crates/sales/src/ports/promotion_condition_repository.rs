use crate::domain::promotion_condition::PromotionCondition;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionConditionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionCondition>, AppError>;
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionCondition>, AppError>;
    async fn create(&self, condition: &PromotionCondition) -> Result<(), AppError>;
    async fn update(&self, condition: &PromotionCondition) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
