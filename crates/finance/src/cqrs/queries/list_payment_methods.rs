use crate::domain::payment_method::PaymentMethod;
use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListPaymentMethodsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListPaymentMethodsHandler<'a> {
    repo: &'a dyn PaymentMethodRepository,
}
impl<'a> ListPaymentMethodsHandler<'a> {
    pub fn new(repo: &'a dyn PaymentMethodRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListPaymentMethodsQuery,
    ) -> Result<Vec<PaymentMethod>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
