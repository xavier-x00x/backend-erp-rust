//! Implementasi [`StockRepository`] dengan sqlx dan MySQL.
//!
//! `products.stock_quantity` adalah saldo stok agregat satu gudang
//! (lihat `MIGRATION_PLAN.md` Fase 8).

use crate::ports::stock_repository::StockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Repository stok. Koneksi datang dari unit kerja pemanggil.
#[derive(Debug, Default)]
pub struct SqlxStockRepository;

impl SqlxStockRepository {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl StockRepository for SqlxStockRepository {
    async fn add_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
        quantity: i32,
    ) -> Result<(), AppError> {
        let result =
            sqlx::query("UPDATE products SET stock_quantity = stock_quantity + ? WHERE id = ?")
                .bind(quantity)
                .bind(product_id.to_string())
                .execute(uow.conn())
                .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::validation("produk tidak ditemukan"));
        }

        Ok(())
    }
}
