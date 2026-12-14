use crate::{
    domain::point_exclusion::PointExclusion,
    ports::point_exclusion_repository::PointExclusionRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;
pub const MAX_LIMIT: u32 = 100;

pub struct ListPointExclusionsQuery {
    pub store_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPointExclusionsHandler<'a> {
    repo: &'a dyn PointExclusionRepository,
}

impl<'a> ListPointExclusionsHandler<'a> {
    pub fn new(repo: &'a dyn PointExclusionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPointExclusionsQuery,
    ) -> Result<Vec<PointExclusion>, AppError> {
        let limit = query.limit.clamp(1, MAX_LIMIT);
        self.repo.list(query.store_id, limit, query.offset).await
    }
}
