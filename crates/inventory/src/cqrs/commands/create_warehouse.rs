use crate::domain::warehouse::Warehouse;
use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateWarehouseCommand {
    pub store_id: Option<Uuid>,
    pub code: String,
    pub name: String,
}

pub struct CreateWarehouseHandler<'a> {
    repo: &'a dyn WarehouseRepository,
}
impl<'a> CreateWarehouseHandler<'a> {
    pub fn new(repo: &'a dyn WarehouseRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateWarehouseCommand) -> Result<Warehouse, AppError> {
        let warehouse = Warehouse::new(cmd.store_id, cmd.code, cmd.name)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&warehouse).await?;
        Ok(warehouse)
    }
}
