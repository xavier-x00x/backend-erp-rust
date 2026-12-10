use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeactivateChartOfAccountCommand {
    pub id: Uuid,
}
pub struct DeactivateChartOfAccountHandler<'a> {
    repo: &'a dyn ChartOfAccountRepository,
}
impl<'a> DeactivateChartOfAccountHandler<'a> {
    pub fn new(repo: &'a dyn ChartOfAccountRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeactivateChartOfAccountCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
