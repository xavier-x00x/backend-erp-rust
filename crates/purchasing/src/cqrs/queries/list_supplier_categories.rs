use crate::domain::supplier_category::SupplierCategory;
use crate::ports::supplier_category_repository::SupplierCategoryRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListSupplierCategoriesQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListSupplierCategoriesHandler<'a> {
    repo: &'a dyn SupplierCategoryRepository,
}

impl<'a> ListSupplierCategoriesHandler<'a> {
    pub fn new(repo: &'a dyn SupplierCategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListSupplierCategoriesQuery,
    ) -> Result<Vec<SupplierCategory>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
