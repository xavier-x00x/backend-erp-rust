use crate::domain::stock_opname::StockOpname;
use crate::ports::stock_opname_repository::StockOpnameRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListStockOpnamesQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListStockOpnamesHandler<'a> {
    repo: &'a dyn StockOpnameRepository,
}
impl<'a> ListStockOpnamesHandler<'a> {
    pub fn new(repo: &'a dyn StockOpnameRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: ListStockOpnamesQuery) -> Result<Vec<StockOpname>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
