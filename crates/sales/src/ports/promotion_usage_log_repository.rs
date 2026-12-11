use crate::domain::promotion_usage_log::PromotionUsageLog;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionUsageLogRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PromotionUsageLog>, AppError>;
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionUsageLog>, AppError>;
    async fn create(&self, log: &PromotionUsageLog) -> Result<(), AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
