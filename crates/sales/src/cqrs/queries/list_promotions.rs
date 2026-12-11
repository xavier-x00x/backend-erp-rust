use crate::{domain::promotion::Promotion, ports::PromotionRepository};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPromotionsQuery {
    pub search: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPromotionsHandler<'a> {
    repo: &'a dyn PromotionRepository,
}

impl<'a> ListPromotionsHandler<'a> {
    pub fn new(repo: &'a dyn PromotionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListPromotionsQuery) -> Result<Vec<Promotion>, AppError> {
        self.repo
            .list(query.search.as_deref(), query.limit, query.offset)
            .await
    }
}
