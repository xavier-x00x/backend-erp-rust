use crate::domain::warehouse::Warehouse;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateWarehouseCommand {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

pub struct UpdateWarehouseHandler<'a> {
    repo: &'a dyn WarehouseRepository,
}
impl<'a> UpdateWarehouseHandler<'a> {
    pub fn new(repo: &'a dyn WarehouseRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: UpdateWarehouseCommand) -> Result<Warehouse, AppError> {
        let mut warehouse = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("gudang tidak ditemukan"))?;
        warehouse
            .update(cmd.store_id, cmd.code, cmd.name, cmd.is_active)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.update(&warehouse).await?;
        Ok(warehouse)
    }
}
