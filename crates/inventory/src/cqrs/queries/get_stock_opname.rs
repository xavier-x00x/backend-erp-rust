use crate::domain::stock_opname::StockOpname;
use crate::ports::stock_opname_repository::StockOpnameRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockOpnameQuery {
    pub id: Uuid,
}
pub struct GetStockOpnameHandler<'a> {
    repo: &'a dyn StockOpnameRepository,
}
impl<'a> GetStockOpnameHandler<'a> {
    pub fn new(repo: &'a dyn StockOpnameRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetStockOpnameQuery) -> Result<StockOpname, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("stock opname tidak ditemukan"))
    }
}
