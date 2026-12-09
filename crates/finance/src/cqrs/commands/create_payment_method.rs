use crate::domain::payment_method::PaymentMethod;
use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::error::AppError;

pub struct CreatePaymentMethodCommand {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}
pub struct CreatePaymentMethodHandler<'a> {
    repo: &'a dyn PaymentMethodRepository,
}
impl<'a> CreatePaymentMethodHandler<'a> {
    pub fn new(repo: &'a dyn PaymentMethodRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreatePaymentMethodCommand) -> Result<PaymentMethod, AppError> {
        let item = PaymentMethod::new(cmd.code, cmd.name, cmd.description)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
