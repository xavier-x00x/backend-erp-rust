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

    /// Kurangi stok. `409` bila saldo tidak cukup, `422` bila produk tidak ada.
    async fn reduce_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
        quantity: i32,
    ) -> Result<(), AppError>;

    /// Saldo stok satu produk di luar transaksi (untuk perencanaan).
    async fn stock_quantity(&self, product_id: Uuid) -> Result<i32, AppError>;
}
