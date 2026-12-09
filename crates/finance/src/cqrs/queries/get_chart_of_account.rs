use crate::domain::chart_of_account::ChartOfAccount;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetChartOfAccountQuery {
    pub id: Uuid,
}
pub struct GetChartOfAccountHandler<'a> {
    repo: &'a dyn ChartOfAccountRepository,
}
impl<'a> GetChartOfAccountHandler<'a> {
    pub fn new(repo: &'a dyn ChartOfAccountRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetChartOfAccountQuery) -> Result<ChartOfAccount, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("chart of account tidak ditemukan"))
    }
}
