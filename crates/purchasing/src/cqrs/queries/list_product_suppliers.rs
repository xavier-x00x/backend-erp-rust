use crate::domain::product_supplier::ProductSupplier;
use crate::ports::product_supplier_repository::ProductSupplierRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListProductSuppliersQuery {
    pub product_id: Option<Uuid>,
    pub limit: u32,
    pub offset: u32,
}

pub struct ListProductSuppliersHandler<'a> {
    repo: &'a dyn ProductSupplierRepository,
}

impl<'a> ListProductSuppliersHandler<'a> {
    pub fn new(repo: &'a dyn ProductSupplierRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListProductSuppliersQuery,
    ) -> Result<Vec<ProductSupplier>, AppError> {
        self.repo
            .list(query.product_id, query.limit, query.offset)
            .await
    }
}
