use crate::domain::product_supplier::ProductSupplier;
use crate::ports::product_supplier_repository::ProductSupplierRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetProductSupplierQuery {
    pub id: Uuid,
}

pub struct GetProductSupplierHandler<'a> {
    repo: &'a dyn ProductSupplierRepository,
}

impl<'a> GetProductSupplierHandler<'a> {
    pub fn new(repo: &'a dyn ProductSupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetProductSupplierQuery,
    ) -> Result<ProductSupplier, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("hubungan produk-supplier tidak ditemukan"))
    }
}
