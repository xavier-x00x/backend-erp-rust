use crate::{
    domain::stock_transfer::StockTransfer,
    ports::stock_transfer_repository::StockTransferRepository,
};
use shared::error::AppError;

pub struct ListStockTransfersQuery;

pub struct ListStockTransfersHandler<'a> {
    repo: &'a dyn StockTransferRepository,
}

impl<'a> ListStockTransfersHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        _query: ListStockTransfersQuery,
    ) -> Result<Vec<StockTransfer>, AppError> {
        self.repo.list().await
    }
}
