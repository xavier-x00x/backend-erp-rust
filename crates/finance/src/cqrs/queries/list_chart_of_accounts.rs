use crate::domain::chart_of_account::ChartOfAccount;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListChartOfAccountsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListChartOfAccountsHandler<'a> {
    repo: &'a dyn ChartOfAccountRepository,
}
impl<'a> ListChartOfAccountsHandler<'a> {
    pub fn new(repo: &'a dyn ChartOfAccountRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListChartOfAccountsQuery,
    ) -> Result<Vec<ChartOfAccount>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
