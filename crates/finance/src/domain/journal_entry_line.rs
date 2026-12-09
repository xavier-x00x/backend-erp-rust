use bigdecimal::BigDecimal;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntryLine {
    pub id: Uuid,
    pub journal_entry_id: Uuid,
    pub account_id: Uuid,
    pub debit: BigDecimal,
    pub credit: BigDecimal,
    pub description: Option<String>,
    pub line_order: i32,
}

impl JournalEntryLine {
    pub fn new(
        journal_entry_id: Uuid,
        account_id: Uuid,
        debit: BigDecimal,
        credit: BigDecimal,
        description: Option<String>,
        line_order: i32,
    ) -> Result<Self, JournalEntryLineError> {
        let zero = BigDecimal::from(0);
        let debit_filled = debit > zero;
        let credit_filled = credit > zero;
        if debit < zero || credit < zero || debit_filled == credit_filled {
            return Err(JournalEntryLineError::InvalidAmount);
        }
        let description = description
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        Ok(Self {
            id: Uuid::now_v7(),
            journal_entry_id,
            account_id,
            debit,
            credit,
            description,
            line_order,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum JournalEntryLineError {
    #[error("baris jurnal harus berisi debit atau kredit, tidak keduanya")]
    InvalidAmount,
}
