use crate::{domain::promotion_usage_log::PromotionUsageLog, ports::PromotionUsageLogRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct ListPromotionUsageLogsQuery {
    pub promotion_id: Uuid,
}

pub struct ListPromotionUsageLogsHandler<'a> {
    repo: &'a dyn PromotionUsageLogRepository,
}

impl<'a> ListPromotionUsageLogsHandler<'a> {
    pub fn new(repo: &'a dyn PromotionUsageLogRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPromotionUsageLogsQuery,
    ) -> Result<Vec<PromotionUsageLog>, AppError> {
        self.repo.list_by_promotion(query.promotion_id).await
    }
}
