use crate::{domain::pos_return::PosReturn, ports::pos_return_repository::PosReturnRepository};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPosReturnsQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPosReturnsHandler<'a> {
    repo: &'a dyn PosReturnRepository,
}

impl<'a> ListPosReturnsHandler<'a> {
    pub fn new(repo: &'a dyn PosReturnRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListPosReturnsQuery) -> Result<Vec<PosReturn>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
