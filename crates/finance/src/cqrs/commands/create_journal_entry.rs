use crate::domain::journal_entry::JournalEntry;
use crate::ports::journal_entry_repository::JournalEntryRepository;
use jiff::civil::Date as CivilDate;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateJournalEntryCommand {
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: CivilDate,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}
pub struct CreateJournalEntryHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}
impl<'a> CreateJournalEntryHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateJournalEntryCommand) -> Result<JournalEntry, AppError> {
        let item = JournalEntry::new(
            cmd.reference_number,
            cmd.description,
            cmd.entry_date,
            cmd.notes,
            cmd.created_by,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
