use crate::domain::store::Store;
use crate::ports::store_repository::StoreRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListStoresQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListStoresHandler<'a> {
    repo: &'a dyn StoreRepository,
}
impl<'a> ListStoresHandler<'a> {
    pub fn new(repo: &'a dyn StoreRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: ListStoresQuery) -> Result<Vec<Store>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
