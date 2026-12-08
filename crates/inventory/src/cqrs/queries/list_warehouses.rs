use crate::domain::warehouse::Warehouse;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use uuid::Uuid;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListWarehousesQuery {
    pub limit: u32,
    pub offset: u32,
    pub store_id: Option<Uuid>,
}
pub struct ListWarehousesHandler<'a> {
    repo: &'a dyn WarehouseRepository,
}
impl<'a> ListWarehousesHandler<'a> {
    pub fn new(repo: &'a dyn WarehouseRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: ListWarehousesQuery) -> Result<Vec<Warehouse>, AppError> {
        if let Some(store_id) = query.store_id {
            self.repo.list_by_store(store_id).await
        } else {
            self.repo.list(query.limit, query.offset).await
        }
    }
}
