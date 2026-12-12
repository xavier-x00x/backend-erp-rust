use crate::domain::promotion_usage_log::PromotionUsageLog;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PromotionUsageLogRepository: Send + Sync {
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<PromotionUsageLog>, AppError>;
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        log: &PromotionUsageLog,
    ) -> Result<(), AppError>;

    async fn count_by_promotion_customer(
        &self,
        uow: &mut UnitOfWork<'_>,
        promotion_id: Uuid,
        customer_id: Uuid,
        since: Option<time::Date>,
    ) -> Result<i64, AppError>;
}
