use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Perubahan saldo stok. Menerima unit kerja agar ikut transaksi pemanggil.
#[async_trait::async_trait]
pub trait StockRepository: Send + Sync {
    async fn add_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
        quantity: i32,
    ) -> Result<(), AppError>;
}
