use crate::domain::store::Store;
use crate::ports::store_repository::StoreRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStoreQuery {
    pub id: Uuid,
}
pub struct GetStoreHandler<'a> {
    repo: &'a dyn StoreRepository,
}
impl<'a> GetStoreHandler<'a> {
    pub fn new(repo: &'a dyn StoreRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetStoreQuery) -> Result<Store, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("toko tidak ditemukan"))
    }
}
