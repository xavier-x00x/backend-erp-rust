use crate::domain::supplier_category::SupplierCategory;
use crate::ports::supplier_category_repository::SupplierCategoryRepository;
use shared::error::AppError;

pub struct CreateSupplierCategoryCommand {
    pub name: String,
    pub description: Option<String>,
}

pub struct CreateSupplierCategoryHandler<'a> {
    repo: &'a dyn SupplierCategoryRepository,
}

impl<'a> CreateSupplierCategoryHandler<'a> {
    pub fn new(repo: &'a dyn SupplierCategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreateSupplierCategoryCommand,
    ) -> Result<SupplierCategory, AppError> {
        let category = SupplierCategory::new(cmd.name, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&category).await?;

        Ok(category)
    }
}
