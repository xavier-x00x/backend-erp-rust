use crate::domain::monthly_ap_balance::MonthlyApBalance;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait MonthlyApBalanceRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<MonthlyApBalance>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<MonthlyApBalance>, AppError>;
    async fn create(&self, item: &MonthlyApBalance) -> Result<(), AppError>;
}
