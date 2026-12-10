use crate::{
    domain::pos_register::PosRegister, ports::pos_register_repository::PosRegisterRepository,
};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPosRegistersQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPosRegistersHandler<'a> {
    repo: &'a dyn PosRegisterRepository,
}

impl<'a> ListPosRegistersHandler<'a> {
    pub fn new(repo: &'a dyn PosRegisterRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListPosRegistersQuery) -> Result<Vec<PosRegister>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
