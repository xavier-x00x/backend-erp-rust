use crate::domain::supplier::Supplier;
use crate::ports::supplier_repository::SupplierRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListSuppliersQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListSuppliersHandler<'a> {
    repo: &'a dyn SupplierRepository,
}

impl<'a> ListSuppliersHandler<'a> {
    pub fn new(repo: &'a dyn SupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListSuppliersQuery) -> Result<Vec<Supplier>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
