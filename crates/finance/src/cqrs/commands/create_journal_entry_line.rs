use crate::domain::journal_entry_line::JournalEntryLine;
use crate::ports::journal_entry_line_repository::JournalEntryLineRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateJournalEntryLineCommand {
    pub journal_entry_id: Uuid,
    pub account_id: Uuid,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub description: Option<String>,
    pub line_order: i32,
}
pub struct CreateJournalEntryLineHandler<'a> {
    repo: &'a dyn JournalEntryLineRepository,
}
impl<'a> CreateJournalEntryLineHandler<'a> {
    pub fn new(repo: &'a dyn JournalEntryLineRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: CreateJournalEntryLineCommand,
    ) -> Result<JournalEntryLine, AppError> {
        let item = JournalEntryLine::new(
            cmd.journal_entry_id,
            cmd.account_id,
            cmd.debit,
            cmd.credit,
            cmd.description,
            cmd.line_order,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
