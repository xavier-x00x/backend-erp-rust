use crate::{
    domain::sales_item_promotion::SalesItemPromotion, ports::SalesItemPromotionRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct ListSalesItemPromotionsQuery {
    pub pos_invoice_item_id: Option<Uuid>,
    pub promotion_id: Option<Uuid>,
}

pub struct ListSalesItemPromotionsHandler<'a> {
    repo: &'a dyn SalesItemPromotionRepository,
}

impl<'a> ListSalesItemPromotionsHandler<'a> {
    pub fn new(repo: &'a dyn SalesItemPromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListSalesItemPromotionsQuery,
    ) -> Result<Vec<SalesItemPromotion>, AppError> {
        if let Some(item_id) = query.pos_invoice_item_id {
            return self.repo.list_by_item(item_id).await;
        }
        if let Some(promotion_id) = query.promotion_id {
            return self.repo.list_by_promotion(promotion_id).await;
        }
        Err(AppError::validation(
            "pos_invoice_item_id atau promotion_id wajib diisi",
        ))
    }
}
