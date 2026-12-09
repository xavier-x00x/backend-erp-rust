use jiff::{Timestamp, civil::Date as CivilDate};
use uuid::Uuid;

pub const MAX_REFERENCE_NUMBER_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub id: Uuid,
    pub reference_number: String,
    pub description: Option<String>,
    pub entry_date: CivilDate,
    pub posted: bool,
    pub created_by: Option<Uuid>,
    pub posted_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl JournalEntry {
    pub fn new(
        reference_number: impl Into<String>,
        description: Option<String>,
        entry_date: CivilDate,
        notes: Option<String>,
        created_by: Option<Uuid>,
    ) -> Result<Self, JournalEntryError> {
        let reference_number = reference_number.into().trim().to_string();
        if reference_number.is_empty()
            || reference_number.chars().count() > MAX_REFERENCE_NUMBER_LEN
        {
            return Err(JournalEntryError::InvalidReferenceNumber);
        }
        let description = description
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let notes = notes
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let now = Timestamp::now();
        Ok(Self {
            id: Uuid::now_v7(),
            reference_number,
            description,
            entry_date,
            posted: false,
            created_by,
            posted_at: None,
            notes,
            created_at: now,
            updated_at: now,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum JournalEntryError {
    #[error("nomor referensi jurnal tidak valid")]
    InvalidReferenceNumber,
}
