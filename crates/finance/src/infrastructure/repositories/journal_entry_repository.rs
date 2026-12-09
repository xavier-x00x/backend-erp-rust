use crate::domain::journal_entry::JournalEntry;
use crate::infrastructure::models::JournalEntryRow;
use crate::ports::journal_entry_repository::JournalEntryRepository;
use shared::{
    error::{AppError, map_write_violation},
    time_conv::{date_to_sql, ts_to_sql},
};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxJournalEntryRepository {
    pool: MySqlPool,
}
impl SqlxJournalEntryRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl JournalEntryRepository for SqlxJournalEntryRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntry>, AppError> {
        let row = sqlx::query_as::<_, JournalEntryRow>(
            "SELECT id, reference_number, description, entry_date, posted, created_by, posted_at, notes, created_at, updated_at FROM journal_entries WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntry>, AppError> {
        let rows = sqlx::query_as::<_, JournalEntryRow>(
            "SELECT id, reference_number, description, entry_date, posted, created_by, posted_at, notes, created_at, updated_at FROM journal_entries ORDER BY entry_date DESC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &JournalEntry) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO journal_entries (id, reference_number, description, entry_date, posted, created_by, posted_at, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(&item.reference_number)
        .bind(&item.description)
        .bind(date_to_sql(item.entry_date))
        .bind(item.posted)
        .bind(item.created_by.map(|v| v.to_string()))
        .bind(item.posted_at.map(ts_to_sql))
        .bind(&item.notes)
        .bind(ts_to_sql(item.created_at))
        .bind(ts_to_sql(item.updated_at))
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_write_violation(
                err,
                "nomor referensi jurnal sudah dipakai",
                "pengguna tidak ditemukan",
            )
        })?;
        Ok(())
    }
}
