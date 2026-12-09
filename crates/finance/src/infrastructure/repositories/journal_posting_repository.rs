//! Implementasi [`JournalPostingRepository`] dengan sqlx dan MySQL.

use crate::{
    domain::{journal_entry::JournalEntry, journal_entry_line::JournalEntryLine},
    ports::journal_posting_repository::JournalPostingRepository,
};
use shared::{
    error::{AppError, map_foreign_key_violation, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
    uow::UnitOfWork,
};
use uuid::Uuid;

/// Repository posting jurnal. Koneksi datang dari unit kerja pemanggil.
#[derive(Debug, Default)]
pub struct SqlxJournalPostingRepository;

impl SqlxJournalPostingRepository {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl JournalPostingRepository for SqlxJournalPostingRepository {
    async fn post_entry(
        &self,
        uow: &mut UnitOfWork<'_>,
        entry: &JournalEntry,
        lines: &[JournalEntryLine],
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO journal_entries (id, reference_number, description, entry_date, posted, \
             created_by, posted_at, notes, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry.id.to_string())
        .bind(&entry.reference_number)
        .bind(&entry.description)
        .bind(date_to_sql(entry.entry_date))
        .bind(entry.posted)
        .bind(entry.created_by.map(|value| value.to_string()))
        .bind(entry.posted_at.map(ts_to_sql))
        .bind(&entry.notes)
        .bind(ts_to_sql(entry.created_at))
        .bind(ts_to_sql(entry.updated_at))
        .execute(uow.conn())
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor referensi jurnal sudah dipakai",
                "pengguna tidak ditemukan",
            )
        })?;

        for line in lines {
            sqlx::query(
                "INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, \
                 credit, description, line_order) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(line.id.to_string())
            .bind(line.journal_entry_id.to_string())
            .bind(line.account_id.to_string())
            .bind(&line.debit)
            .bind(&line.credit)
            .bind(&line.description)
            .bind(line.line_order)
            .execute(uow.conn())
            .await
            .map_err(|err| {
                map_foreign_key_violation(err, "journal entry atau akun tidak ditemukan")
            })?;
        }

        Ok(())
    }

    async fn find_account_id_by_code(
        &self,
        uow: &mut UnitOfWork<'_>,
        code: &str,
    ) -> Result<Option<Uuid>, AppError> {
        let id = sqlx::query_scalar::<_, String>("SELECT id FROM chart_of_accounts WHERE code = ?")
            .bind(code)
            .fetch_optional(uow.conn())
            .await?;

        id.map(|value| {
            Uuid::parse_str(&value)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id akun tidak valid")))
        })
        .transpose()
    }
}
