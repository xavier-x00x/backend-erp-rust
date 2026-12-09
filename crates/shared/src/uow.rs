//! Satu unit kerja: satu request tulis = satu transaksi.
//!
//! Modul lain memakai handle ini agar repository dan port tidak perlu menyebut
//! tipe `sqlx` di signature-nya.

use crate::error::AppError;
use sqlx::{MySql, MySqlConnection, MySqlPool, Transaction};

/// Pembungkus transaksi MySQL.
pub struct UnitOfWork<'a> {
    tx: Transaction<'a, MySql>,
}

impl<'a> UnitOfWork<'a> {
    pub async fn begin(pool: &'a MySqlPool) -> Result<Self, AppError> {
        Ok(Self {
            tx: pool.begin().await?,
        })
    }

    /// Koneksi transaksi untuk repository.
    pub fn conn(&mut self) -> &mut MySqlConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), AppError> {
        self.tx.commit().await?;
        Ok(())
    }

    /// Rollback eksplisit. Tanpa panggilan ini transaksi di-rollback saat drop.
    pub async fn rollback(self) -> Result<(), AppError> {
        self.tx.rollback().await?;
        Ok(())
    }
}
