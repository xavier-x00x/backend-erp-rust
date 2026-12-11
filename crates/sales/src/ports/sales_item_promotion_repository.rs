use crate::domain::sales_item_promotion::SalesItemPromotion;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait SalesItemPromotionRepository: Send + Sync {
    async fn list_by_item(
        &self,
        pos_invoice_item_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError>;
    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError>;
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        record: &SalesItemPromotion,
    ) -> Result<(), AppError>;
}
