use crate::{
    domain::stock_transfer::StockTransfer,
    ports::stock_transfer_repository::StockTransferRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetStockTransferQuery {
    pub id: Uuid,
}

pub struct GetStockTransferHandler<'a> {
    repo: &'a dyn StockTransferRepository,
}

impl<'a> GetStockTransferHandler<'a> {
    pub fn new(repo: &'a dyn StockTransferRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetStockTransferQuery,
    ) -> Result<Option<StockTransfer>, AppError> {
        self.repo.find_by_id(query.id).await
    }
}
