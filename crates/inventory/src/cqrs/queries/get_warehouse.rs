use crate::domain::warehouse::Warehouse;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetWarehouseQuery {
    pub id: Uuid,
}
pub struct GetWarehouseHandler<'a> {
    repo: &'a dyn WarehouseRepository,
}
impl<'a> GetWarehouseHandler<'a> {
    pub fn new(repo: &'a dyn WarehouseRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetWarehouseQuery) -> Result<Warehouse, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("gudang tidak ditemukan"))
    }
}
