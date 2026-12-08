use crate::ports::warehouse_repository::WarehouseRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeleteWarehouseCommand {
    pub id: Uuid,
}
pub struct DeleteWarehouseHandler<'a> {
    repo: &'a dyn WarehouseRepository,
}
impl<'a> DeleteWarehouseHandler<'a> {
    pub fn new(repo: &'a dyn WarehouseRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeleteWarehouseCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
