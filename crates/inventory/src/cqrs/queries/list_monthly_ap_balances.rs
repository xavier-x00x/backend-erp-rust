use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::ports::monthly_ap_balance_repository::MonthlyApBalanceRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListMonthlyApBalancesQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListMonthlyApBalancesHandler<'a> {
    repo: &'a dyn MonthlyApBalanceRepository,
}
impl<'a> ListMonthlyApBalancesHandler<'a> {
    pub fn new(repo: &'a dyn MonthlyApBalanceRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListMonthlyApBalancesQuery,
    ) -> Result<Vec<MonthlyApBalance>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
