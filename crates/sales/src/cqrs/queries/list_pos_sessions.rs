use crate::{domain::pos_session::PosSession, ports::pos_session_repository::PosSessionRepository};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPosSessionsQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPosSessionsHandler<'a> {
    repo: &'a dyn PosSessionRepository,
}

impl<'a> ListPosSessionsHandler<'a> {
    pub fn new(repo: &'a dyn PosSessionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListPosSessionsQuery) -> Result<Vec<PosSession>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
