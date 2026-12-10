use crate::{
    domain::pos_return::{PosReturn, PosReturnItem},
    ports::pos_return_repository::PosReturnRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPosReturnQuery {
    pub id: Uuid,
}

pub struct GetPosReturnHandler<'a> {
    repo: &'a dyn PosReturnRepository,
}

impl<'a> GetPosReturnHandler<'a> {
    pub fn new(repo: &'a dyn PosReturnRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPosReturnQuery,
    ) -> Result<(PosReturn, Vec<PosReturnItem>), AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("retur tidak ditemukan"))
    }
}
