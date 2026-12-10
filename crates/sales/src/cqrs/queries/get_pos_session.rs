use crate::{domain::pos_session::PosSession, ports::pos_session_repository::PosSessionRepository};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPosSessionQuery {
    pub id: Uuid,
}

pub struct GetPosSessionHandler<'a> {
    repo: &'a dyn PosSessionRepository,
}

impl<'a> GetPosSessionHandler<'a> {
    pub fn new(repo: &'a dyn PosSessionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPosSessionQuery) -> Result<PosSession, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))
    }
}
