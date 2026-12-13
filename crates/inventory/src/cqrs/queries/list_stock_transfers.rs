use crate::{
    domain::{report_filter::StockTransferListFilter, stock_transfer::StockTransfer},
    ports::stock_transfer_repository::StockTransferRepository,
};
use shared::error::AppError;

pub struct ListStockTransfersQuery(pub StockTransferListFilter);

pub struct ListStockTransfersHandler<'a> {
    repo: &'a dyn StockTransferRepository,
}

impl<'a> ListStockTransfersHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListStockTransfersQuery,
    ) -> Result<(Vec<StockTransfer>, u64), AppError> {
        self.repo.list_filtered(&query.0).await
    }
}
