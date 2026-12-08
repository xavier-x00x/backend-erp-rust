use crate::ports::store_repository::StoreRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct DeleteStoreCommand {
    pub id: Uuid,
}
pub struct DeleteStoreHandler<'a> {
    repo: &'a dyn StoreRepository,
}
impl<'a> DeleteStoreHandler<'a> {
    pub fn new(repo: &'a dyn StoreRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: DeleteStoreCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}
