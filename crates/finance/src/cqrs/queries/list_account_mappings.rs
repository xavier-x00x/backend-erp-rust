use crate::domain::account_mapping::AccountMapping;
use crate::ports::account_mapping_repository::AccountMappingRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListAccountMappingsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListAccountMappingsHandler<'a> {
    repo: &'a dyn AccountMappingRepository,
}
impl<'a> ListAccountMappingsHandler<'a> {
    pub fn new(repo: &'a dyn AccountMappingRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListAccountMappingsQuery,
    ) -> Result<Vec<AccountMapping>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
