use crate::domain::account_mapping::AccountMapping;
use crate::ports::account_mapping_repository::AccountMappingRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetAccountMappingQuery {
    pub id: Uuid,
}
pub struct GetAccountMappingHandler<'a> {
    repo: &'a dyn AccountMappingRepository,
}
impl<'a> GetAccountMappingHandler<'a> {
    pub fn new(repo: &'a dyn AccountMappingRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetAccountMappingQuery) -> Result<AccountMapping, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("account mapping tidak ditemukan"))
    }
}
