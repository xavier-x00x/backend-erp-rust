use crate::domain::journal_entry::JournalEntry;
use crate::ports::journal_entry_repository::JournalEntryRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListJournalEntriesQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListJournalEntriesHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}
impl<'a> ListJournalEntriesHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListJournalEntriesQuery,
    ) -> Result<Vec<JournalEntry>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
