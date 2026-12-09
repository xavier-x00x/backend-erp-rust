use crate::domain::journal_entry_line::JournalEntryLine;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait JournalEntryLineRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntryLine>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntryLine>, AppError>;
    async fn create(&self, item: &JournalEntryLine) -> Result<(), AppError>;
}
