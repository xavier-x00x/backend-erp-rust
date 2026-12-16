use crate::domain::account_mapping::AccountMapping;
use crate::ports::account_mapping_repository::AccountMappingRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateAccountMappingCommand {
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    pub description: Option<String>,
    pub store_id: Option<Uuid>,
}
pub struct CreateAccountMappingHandler<'a> {
    repo: &'a dyn AccountMappingRepository,
}
impl<'a> CreateAccountMappingHandler<'a> {
    pub fn new(repo: &'a dyn AccountMappingRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateAccountMappingCommand,
    ) -> Result<AccountMapping, AppError> {
        let item = AccountMapping::new(
            cmd.from_account_id,
            cmd.to_account_id,
            cmd.description,
            cmd.store_id,
        );
        self.repo.create(&item).await?;
        Ok(item)
    }
}
