use crate::{domain::promotion::Promotion, ports::PromotionRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPromotionQuery {
    pub id: Uuid,
}

pub struct GetPromotionHandler<'a> {
    repo: &'a dyn PromotionRepository,
}

impl<'a> GetPromotionHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPromotionQuery) -> Result<Promotion, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("promo tidak ditemukan"))
    }
}
