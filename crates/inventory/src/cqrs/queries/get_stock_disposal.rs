use crate::domain::stock_disposal::StockDisposal;
use crate::ports::stock_disposal_repository::StockDisposalRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockDisposalQuery {
    pub id: Uuid,
}
pub struct GetStockDisposalHandler<'a> {
    repo: &'a dyn StockDisposalRepository,
}
impl<'a> GetStockDisposalHandler<'a> {
    pub fn new(repo: &'a dyn StockDisposalRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetStockDisposalQuery) -> Result<StockDisposal, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("stock disposal tidak ditemukan"))
    }
}
