use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::supplier_category::SupplierCategory,
    ports::supplier_category_repository::SupplierCategoryRepository,
};

pub struct UpdateSupplierCategoryCommand {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub is_active: Option<bool>,
}

pub struct UpdateSupplierCategoryHandler<'a> {
    repo: &'a dyn SupplierCategoryRepository,
}

impl<'a> UpdateSupplierCategoryHandler<'a> {
    pub fn new(repo: &'a dyn SupplierCategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: UpdateSupplierCategoryCommand,
    ) -> Result<SupplierCategory, AppError> {
        let mut category = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("kategori supplier tidak ditemukan"))?;

        let name = cmd.name.unwrap_or_else(|| category.name.clone());
        let description = match cmd.description {
            Some(value) => value,
            None => category.description.clone(),
        };
        let is_active = cmd.is_active.unwrap_or(category.is_active);

        category
            .update(name, description, is_active)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&category).await?;

        Ok(category)
    }
}
