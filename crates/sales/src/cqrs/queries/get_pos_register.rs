use crate::{
    domain::pos_register::PosRegister, ports::pos_register_repository::PosRegisterRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPosRegisterQuery {
    pub id: Uuid,
}

pub struct GetPosRegisterHandler<'a> {
    repo: &'a dyn PosRegisterRepository,
}

impl<'a> GetPosRegisterHandler<'a> {
    pub fn new(repo: &'a dyn PosRegisterRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetPosRegisterQuery) -> Result<PosRegister, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("register tidak ditemukan"))
    }
}
