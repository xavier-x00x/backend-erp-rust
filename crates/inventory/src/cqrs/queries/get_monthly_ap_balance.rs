use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::ports::monthly_ap_balance_repository::MonthlyApBalanceRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetMonthlyApBalanceQuery {
    pub id: Uuid,
}
pub struct GetMonthlyApBalanceHandler<'a> {
    repo: &'a dyn MonthlyApBalanceRepository,
}
impl<'a> GetMonthlyApBalanceHandler<'a> {
    pub fn new(repo: &'a dyn MonthlyApBalanceRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: GetMonthlyApBalanceQuery,
    ) -> Result<MonthlyApBalance, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("monthly ap balance tidak ditemukan"))
    }
}
