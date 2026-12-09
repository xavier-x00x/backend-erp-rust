use crate::domain::journal_entry::JournalEntry;
use crate::ports::journal_entry_repository::JournalEntryRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetJournalEntryQuery {
    pub id: Uuid,
}
pub struct GetJournalEntryHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}
impl<'a> GetJournalEntryHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: GetJournalEntryQuery) -> Result<JournalEntry, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("journal entry tidak ditemukan"))
    }
}
