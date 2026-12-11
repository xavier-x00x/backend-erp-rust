use crate::domain::promotion_target_item::PromotionTargetItem;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionTargetItemRepository: Send + Sync {
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionTargetItem>, AppError>;
    async fn create(&self, item: &PromotionTargetItem) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
