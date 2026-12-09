use crate::domain::monthly_ap_balance::MonthlyApBalance;
use crate::ports::monthly_ap_balance_repository::MonthlyApBalanceRepository;
use bigdecimal::BigDecimal;
use jiff::civil::Date as CivilDate;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateMonthlyApBalanceCommand {
    pub warehouse_id: Uuid,
    pub month: CivilDate,
    pub total_amount: BigDecimal,
    pub paid_amount: BigDecimal,
}
pub struct CreateMonthlyApBalanceHandler<'a> {
    repo: &'a dyn MonthlyApBalanceRepository,
}
impl<'a> CreateMonthlyApBalanceHandler<'a> {
    pub fn new(repo: &'a dyn MonthlyApBalanceRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateMonthlyApBalanceCommand,
    ) -> Result<MonthlyApBalance, AppError> {
        let item = MonthlyApBalance::new(
            cmd.warehouse_id,
            cmd.month,
            cmd.total_amount,
            cmd.paid_amount,
        );
        self.repo.create(&item).await?;
        Ok(item)
    }
}
