use crate::domain::journal_entry_line::JournalEntryLine;
use crate::ports::journal_entry_line_repository::JournalEntryLineRepository;
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;
pub struct ListJournalEntryLinesQuery {
    pub limit: u32,
    pub offset: u32,
}
pub struct ListJournalEntryLinesHandler<'a> {
    repo: &'a dyn JournalEntryLineRepository,
}
impl<'a> ListJournalEntryLinesHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryLineRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: ListJournalEntryLinesQuery,
    ) -> Result<Vec<JournalEntryLine>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
