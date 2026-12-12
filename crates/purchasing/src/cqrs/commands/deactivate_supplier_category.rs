use shared::error::AppError;
use uuid::Uuid;

use crate::ports::supplier_category_repository::SupplierCategoryRepository;

pub struct DeactivateSupplierCategoryCommand {
    pub id: Uuid,
}

pub struct DeactivateSupplierCategoryHandler<'a> {
    repo: &'a dyn SupplierCategoryRepository,
}

impl<'a> DeactivateSupplierCategoryHandler<'a> {
    pub fn new(repo: &'a dyn SupplierCategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivateSupplierCategoryCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}
