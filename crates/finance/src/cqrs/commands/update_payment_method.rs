use crate::domain::payment_method::PaymentMethod;
use crate::ports::payment_method_repository::PaymentMethodRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdatePaymentMethodCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}
pub struct UpdatePaymentMethodHandler<'a> {
    repo: &'a dyn PaymentMethodRepository,
}
impl<'a> UpdatePaymentMethodHandler<'a> {
    pub fn new(repo: &'a dyn PaymentMethodRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: UpdatePaymentMethodCommand) -> Result<PaymentMethod, AppError> {
        let mut item = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("metode pembayaran tidak ditemukan"))?;

        item.update(cmd.code, cmd.name, cmd.description, cmd.is_active)
            .map_err(|e| AppError::validation(e.to_string()))?;

        self.repo.update(&item).await?;
        Ok(item)
    }
}
