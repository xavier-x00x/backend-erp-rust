use crate::domain::sales_item_promotion::SalesItemPromotion;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait SalesItemPromotionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SalesItemPromotion>, AppError>;
    async fn list_by_item(
        &self,
        pos_invoice_item_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError>;
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError>;
    async fn create(&self, record: &SalesItemPromotion) -> Result<(), AppError>;
}
