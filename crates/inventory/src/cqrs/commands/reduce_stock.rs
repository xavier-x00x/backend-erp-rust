use crate::ports::stock_repository::StockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kurangi stok satu produk di dalam transaksi pemanggil.
pub struct ReduceStockCommand {
    pub product_id: Uuid,
    pub quantity: i32,
}

pub struct ReduceStockHandler<'a> {
    repo: &'a dyn StockRepository,
}

impl<'a> ReduceStockHandler<'a> {
    pub fn new(repo: &'a dyn StockRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ReduceStockCommand,
    ) -> Result<(), AppError> {
        self.repo
            .reduce_stock(uow, cmd.product_id, cmd.quantity)
            .await
    }
}
