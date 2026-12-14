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

use crate::ports::number_sequence_repository::NumberSequenceRepository;

/// Penerbit nomor urut berbasis tabel `number_sequences`.
pub struct SqlxNumberSequenceRepository {}

impl SqlxNumberSequenceRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for SqlxNumberSequenceRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl NumberSequenceRepository for SqlxNumberSequenceRepository {
    async fn next_number(
        &self,
        uow: &mut shared::uow::UnitOfWork<'_>,
        prefix: &str,
        period: &str,
    ) -> Result<i32, AppError> {
        let terakhir: Option<i32> = sqlx::query_scalar(
            "SELECT last_number FROM number_sequences \
             WHERE prefix = ? AND period = ? FOR UPDATE",
        )
        .bind(prefix)
        .bind(period)
        .fetch_optional(uow.conn())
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
                .execute(uow.conn())
                .await?;

                berikut
            }
            None => {
                sqlx::query(
                    "INSERT INTO number_sequences (prefix, period, last_number) VALUES (?, ?, 1)",
                )
                .bind(prefix)
                .bind(period)
                .execute(uow.conn())
                .await?;

                1
            }
        };

        Ok(nomor)
    }
}
