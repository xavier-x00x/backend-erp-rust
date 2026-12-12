use crate::domain::supplier_category::SupplierCategory;
use crate::ports::supplier_category_repository::SupplierCategoryRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetSupplierCategoryQuery {
    pub id: Uuid,
}

pub struct GetSupplierCategoryHandler<'a> {
    repo: &'a dyn SupplierCategoryRepository,
}

impl<'a> GetSupplierCategoryHandler<'a> {
    pub fn new(repo: &'a dyn SupplierCategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetSupplierCategoryQuery,
    ) -> Result<SupplierCategory, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("kategori supplier tidak ditemukan"))
    }
}
