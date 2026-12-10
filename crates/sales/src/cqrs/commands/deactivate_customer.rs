use crate::ports::customer_repository::CustomerRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeactivateCustomerCommand {
    pub id: Uuid,
}

pub struct DeactivateCustomerHandler<'a> {
    repo: &'a dyn CustomerRepository,
}

impl<'a> DeactivateCustomerHandler<'a> {
    pub fn new(repo: &'a dyn CustomerRepository) -> Self {
        Self { repo }
    }

    /// Menonaktifkan customer; baris tidak dihapus.
    pub async fn handle(&self, cmd: DeactivateCustomerCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
