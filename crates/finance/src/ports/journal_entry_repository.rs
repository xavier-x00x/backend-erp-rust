use crate::domain::journal_entry::JournalEntry;
use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait JournalEntryRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<JournalEntry>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<JournalEntry>, AppError>;
    async fn create(&self, item: &JournalEntry) -> Result<(), AppError>;
}
