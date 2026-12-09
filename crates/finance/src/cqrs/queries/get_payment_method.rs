use crate::domain::payment_method::PaymentMethod;
use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPaymentMethodQuery {
    pub id: Uuid,
}
pub struct GetPaymentMethodHandler<'a> {
    repo: &'a dyn PaymentMethodRepository,
}
impl<'a> GetPaymentMethodHandler<'a> {
    pub fn new(repo: &'a dyn PaymentMethodRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetPaymentMethodQuery) -> Result<PaymentMethod, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("payment method tidak ditemukan"))
    }
}
