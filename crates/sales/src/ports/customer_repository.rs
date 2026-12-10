use crate::domain::customer::Customer;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, AppError>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Customer>, AppError>;
    async fn list(
        &self,
        search: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Customer>, AppError>;
    async fn create(&self, customer: &Customer) -> Result<(), AppError>;
    async fn update(&self, customer: &Customer) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
