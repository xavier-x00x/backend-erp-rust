use crate::domain::store::Store;
use crate::ports::store_repository::StoreRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateStoreCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
}

pub struct UpdateStoreHandler<'a> {
    repo: &'a dyn StoreRepository,
}
impl<'a> UpdateStoreHandler<'a> {
    pub fn new(repo: &'a dyn StoreRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: UpdateStoreCommand) -> Result<Store, AppError> {
        let mut store = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("toko tidak ditemukan"))?;
        store
            .update(cmd.code, cmd.name, cmd.address, cmd.is_active)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.update(&store).await?;
        Ok(store)
    }
}
