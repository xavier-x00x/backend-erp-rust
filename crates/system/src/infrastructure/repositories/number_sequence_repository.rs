//! Implementasi [`NumberSequenceRepository`] dengan sqlx dan MySQL.
//!
//! Nomor diambil di dalam transaksi dengan `SELECT ... FOR UPDATE` pada unique
//! key `(prefix, period)`. Baris yang sudah ada dikunci sampai transaksi
//! selesai, sehingga dua request bersamaan mendapat nomor berbeda. Bila baris
//! belum ada, dibuat dengan nilai 1.
//!
//! `INSERT ... LAST_INSERT_ID(1)` sengaja tidak dipakai: kolom `id` adalah
//! AUTO_INCREMENT, sehingga nilai yang dikembalikan `LAST_INSERT_ID()` adalah
//! id baris baru, bukan nomor urut.

use shared::error::AppError;
use sqlx::MySqlPool;

use crate::ports::number_sequence_repository::NumberSequenceRepository;

/// Penerbit nomor urut berbasis tabel `number_sequences`.
pub struct SqlxNumberSequenceRepository {
    pool: MySqlPool,
}

impl SqlxNumberSequenceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl NumberSequenceRepository for SqlxNumberSequenceRepository {
    async fn next_number(&self, prefix: &str, period: &str) -> Result<i32, AppError> {
        let mut tx = self.pool.begin().await?;

        let terakhir: Option<i32> = sqlx::query_scalar(
            "SELECT last_number FROM number_sequences \
             WHERE prefix = ? AND period = ? FOR UPDATE",
        )
        .bind(prefix)
        .bind(period)
        .fetch_optional(&mut *tx)
        .await?;

        let nomor = match terakhir {
            Some(terakhir) => {
                let berikut = terakhir.checked_add(1).ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "nomor urut {prefix}/{period} sudah mencapai batas i32"
                    ))
                })?;

                sqlx::query(
                    "UPDATE number_sequences SET last_number = ? \
                     WHERE prefix = ? AND period = ?",
                )
                .bind(berikut)
                .bind(prefix)
                .bind(period)
                .execute(&mut *tx)
                .await?;

                berikut
            }
            None => {
                sqlx::query(
                    "INSERT INTO number_sequences (prefix, period, last_number) VALUES (?, ?, 1)",
                )
                .bind(prefix)
                .bind(period)
                .execute(&mut *tx)
                .await?;

                1
            }
        };

        tx.commit().await?;

        Ok(nomor)
    }
}
