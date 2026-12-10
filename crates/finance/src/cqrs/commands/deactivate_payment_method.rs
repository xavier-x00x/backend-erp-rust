use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeactivatePaymentMethodCommand {
    pub id: Uuid,
}
pub struct DeactivatePaymentMethodHandler<'a> {
    repo: &'a dyn PaymentMethodRepository,
}
impl<'a> DeactivatePaymentMethodHandler<'a> {
    pub fn new(repo: &'a dyn PaymentMethodRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeactivatePaymentMethodCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
