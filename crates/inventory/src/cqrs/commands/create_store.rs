use crate::domain::store::Store;
use crate::ports::store_repository::StoreRepository;
use shared::error::AppError;

pub struct CreateStoreCommand {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

pub struct CreateStoreHandler<'a> {
    repo: &'a dyn StoreRepository,
}
impl<'a> CreateStoreHandler<'a> {
    pub fn new(repo: &'a dyn StoreRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateStoreCommand) -> Result<Store, AppError> {
        let store = Store::new(cmd.code, cmd.name, cmd.address)
            .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&store).await?;
        Ok(store)
    }
}
