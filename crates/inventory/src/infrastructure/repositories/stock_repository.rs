//! Implementasi [`StockRepository`] dengan sqlx dan MySQL.
//!
//! `products.stock_quantity` adalah saldo stok agregat satu gudang
//! (lihat `MIGRATION_PLAN.md` Fase 8).

use crate::ports::stock_repository::StockRepository;
use shared::{error::AppError, uow::UnitOfWork};
use sqlx::MySqlPool;
use uuid::Uuid;

/// Repository stok. Perubahan saldo memakai koneksi unit kerja pemanggil.
#[derive(Debug, Default)]
pub struct SqlxStockRepository {
    pool: Option<MySqlPool>,
}

impl SqlxStockRepository {
    pub fn new() -> Self {
        Self::default()
    }

    /// Repository dengan pool sendiri, untuk pembacaan di luar transaksi.
    pub fn with_pool(pool: MySqlPool) -> Self {
        Self { pool: Some(pool) }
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
        let exists: Option<String> =
            sqlx::query_scalar("SELECT id FROM products WHERE id = ? FOR UPDATE")
                .bind(product_id.to_string())
                .fetch_optional(uow.conn())
                .await?;

        if exists.is_none() {
            return Err(AppError::validation("produk tidak ditemukan"));
        }

        sqlx::query("UPDATE products SET stock_quantity = stock_quantity + ? WHERE id = ?")
            .bind(quantity)
            .bind(product_id.to_string())
            .execute(uow.conn())
            .await?;

        Ok(())
    }

    async fn reduce_stock(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
        quantity: i32,
    ) -> Result<(), AppError> {
        if quantity < 1 {
            return Err(AppError::validation("jumlah minimal 1"));
        }

        // Kunci baris stok lebih dulu, lalu periksa saldo.
        let current: Option<i32> =
            sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = ? FOR UPDATE")
                .bind(product_id.to_string())
                .fetch_optional(uow.conn())
                .await?;

        match current {
            None => return Err(AppError::validation("produk tidak ditemukan")),
            Some(q) if q < quantity => {
                return Err(AppError::conflict("stok tidak cukup"));
            }
            _ => {}
        }

        sqlx::query("UPDATE products SET stock_quantity = stock_quantity - ? WHERE id = ?")
            .bind(quantity)
            .bind(product_id.to_string())
            .execute(uow.conn())
            .await?;

        Ok(())
    }

    async fn stock_quantity(&self, product_id: Uuid) -> Result<i32, AppError> {
        let pool = self
            .pool
            .as_ref()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("pool stok belum diisi")))?;

        let quantity: Option<i32> =
            sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id = ?")
                .bind(product_id.to_string())
                .fetch_optional(pool)
                .await?;

        quantity.ok_or_else(|| AppError::validation("produk tidak ditemukan"))
    }
}
