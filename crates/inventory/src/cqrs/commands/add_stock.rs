use crate::ports::stock_repository::StockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Tambah stok satu produk di dalam transaksi pemanggil.
pub struct AddStockCommand {
    pub product_id: Uuid,
    pub quantity: i32,
}

pub struct AddStockHandler<'a> {
    repo: &'a dyn StockRepository,
}

impl<'a> AddStockHandler<'a> {
    pub fn new(repo: &'a dyn StockRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: AddStockCommand,
    ) -> Result<(), AppError> {
        if cmd.quantity < 1 {
            return Err(AppError::validation("jumlah minimal 1"));
        }

        self.repo.add_stock(uow, cmd.product_id, cmd.quantity).await
    }
}
