use crate::{
    domain::{journal_entry::JournalEntry, journal_entry_line::JournalEntryLine},
    ports::journal_posting_repository::JournalPostingRepository,
};
use bigdecimal::BigDecimal;
use jiff::{Timestamp, civil::Date as CivilDate};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Satu baris jurnal yang diminta pemanggil. Akun ditunjuk lewat kode.
pub struct JournalPostingLine {
    pub account_code: String,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub description: Option<String>,
}

/// Tulis jurnal yang langsung berstatus posted di dalam transaksi pemanggil.
pub struct PostJournalEntryCommand {
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: CivilDate,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub lines: Vec<JournalPostingLine>,
}

pub struct PostJournalEntryHandler<'a> {
    repo: &'a dyn JournalPostingRepository,
}

impl<'a> PostJournalEntryHandler<'a> {
    pub fn new(repo: &'a dyn JournalPostingRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: PostJournalEntryCommand,
    ) -> Result<JournalEntry, AppError> {
        let now = Timestamp::now();
        let mut entry = JournalEntry::new(
            cmd.reference_number,
            cmd.description,
            cmd.entry_date,
            cmd.notes,
            cmd.created_by,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;
        entry.posted = true;
        entry.posted_at = Some(now);

        if cmd.lines.len() < 2 {
            return Err(AppError::validation("jurnal minimal 2 baris"));
        }

        let total_debit = cmd
            .lines
            .iter()
            .fold(BigDecimal::from(0), |acc, line| acc + line.debit.clone());
        let total_credit = cmd
            .lines
            .iter()
            .fold(BigDecimal::from(0), |acc, line| acc + line.credit.clone());
        if total_debit != total_credit {
            return Err(AppError::validation("total debit dan kredit harus sama"));
        }

        let mut lines = Vec::with_capacity(cmd.lines.len());
        for (index, line) in cmd.lines.into_iter().enumerate() {
            let account_id = self
                .repo
                .find_account_id_by_code(uow, &line.account_code)
                .await?
                .ok_or_else(|| {
                    AppError::Internal(anyhow::anyhow!(
                        "akun {} tidak ada di chart of accounts",
                        line.account_code
                    ))
                })?;

            lines.push(
                JournalEntryLine::new(
                    entry.id,
                    account_id,
                    line.debit,
                    line.credit,
                    line.description,
                    index as i32,
                )
                .map_err(|err| AppError::validation(err.to_string()))?,
            );
        }

        self.repo.post_entry(uow, &entry, &lines).await?;

        Ok(entry)
    }
}
