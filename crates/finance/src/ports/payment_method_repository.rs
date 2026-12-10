use crate::domain::payment_method::PaymentMethod;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait PaymentMethodRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PaymentMethod>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<PaymentMethod>, AppError>;
    async fn create(&self, item: &PaymentMethod) -> Result<(), AppError>;
    async fn update(&self, item: &PaymentMethod) -> Result<(), AppError>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<(), AppError>;
}
