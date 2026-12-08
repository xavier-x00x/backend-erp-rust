use crate::domain::stock_disposal::StockDisposal;
use crate::ports::stock_disposal_repository::StockDisposalRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListStockDisposalsQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListStockDisposalsHandler<'a> {
    repo: &'a dyn StockDisposalRepository,
}
impl<'a> ListStockDisposalsHandler<'a> {
    pub fn new(repo: &'a dyn StockDisposalRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListStockDisposalsQuery,
    ) -> Result<Vec<StockDisposal>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
