use crate::domain::supplier::Supplier;
use crate::ports::supplier_repository::SupplierRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetSupplierQuery {
    pub id: Uuid,
}

pub struct GetSupplierHandler<'a> {
    repo: &'a dyn SupplierRepository,
}

impl<'a> GetSupplierHandler<'a> {
    pub fn new(repo: &'a dyn SupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetSupplierQuery) -> Result<Supplier, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("supplier tidak ditemukan"))
    }
}
