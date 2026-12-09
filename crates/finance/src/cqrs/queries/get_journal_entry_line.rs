use crate::domain::journal_entry_line::JournalEntryLine;
use crate::ports::journal_entry_line_repository::JournalEntryLineRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct GetJournalEntryLineQuery {
    pub id: Uuid,
}
pub struct GetJournalEntryLineHandler<'a> {
    repo: &'a dyn JournalEntryLineRepository,
}
impl<'a> GetJournalEntryLineHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryLineRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        query: GetJournalEntryLineQuery,
    ) -> Result<JournalEntryLine, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("baris jurnal tidak ditemukan"))
    }
}
