use crate::domain::journal_entry_line::JournalEntryLine;
use crate::infrastructure::models::JournalEntryLineRow;
use crate::ports::journal_entry_line_repository::JournalEntryLineRepository;
use shared::error::{AppError, map_foreign_key_violation};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxJournalEntryLineRepository {
    pool: MySqlPool,
}
impl SqlxJournalEntryLineRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl JournalEntryLineRepository for SqlxJournalEntryLineRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntryLine>, AppError> {
        let row = sqlx::query_as::<_, JournalEntryLineRow>(
            "SELECT id, journal_entry_id, account_id, debit, credit, description, line_order FROM journal_entry_lines WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        row.map(TryInto::try_into).transpose()
    }
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntryLine>, AppError> {
        let rows = sqlx::query_as::<_, JournalEntryLineRow>(
            "SELECT id, journal_entry_id, account_id, debit, credit, description, line_order FROM journal_entry_lines ORDER BY line_order ASC, id ASC LIMIT ? OFFSET ?",
        )
        .bind(i64::from(limit))
        .bind(i64::from(offset))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(TryInto::try_into).collect()
    }
    async fn create(&self, item: &JournalEntryLine) -> Result<(), AppError> {
        let posted: Option<bool> =
            sqlx::query_scalar("SELECT posted FROM journal_entries WHERE id = ?")
                .bind(item.journal_entry_id.to_string())
                .fetch_optional(&self.pool)
                .await?;
        if posted.unwrap_or(false) {
            return Err(AppError::conflict(
                "jurnal yang sudah posted tidak bisa diubah",
            ));
        }

        sqlx::query(
            "INSERT INTO journal_entry_lines (id, journal_entry_id, account_id, debit, credit, description, line_order) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(item.id.to_string())
        .bind(item.journal_entry_id.to_string())
        .bind(item.account_id.to_string())
        .bind(item.debit.clone())
        .bind(item.credit.clone())
        .bind(&item.description)
        .bind(item.line_order)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            map_foreign_key_violation(err, "journal entry atau akun tidak ditemukan")
        })?;
        Ok(())
    }
}
