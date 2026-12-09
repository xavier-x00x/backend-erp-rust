use crate::domain::chart_of_account::ChartOfAccount;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateChartOfAccountCommand {
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub parent_id: Option<Uuid>,
}
pub struct CreateChartOfAccountHandler<'a> {
    repo: &'a dyn ChartOfAccountRepository,
}
impl<'a> CreateChartOfAccountHandler<'a> {
    pub fn new(repo: &'a dyn ChartOfAccountRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateChartOfAccountCommand,
    ) -> Result<ChartOfAccount, AppError> {
        let item = ChartOfAccount::new(cmd.code, cmd.name, cmd.account_type, cmd.parent_id)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
