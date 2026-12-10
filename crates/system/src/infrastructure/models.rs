//! Struct `FromRow` yang memetakan tabel MySQL apa adanya.
//!
//! Waktu tetap `time::PrimitiveDateTime`; konversinya ada di `mapper.rs`.

use time::PrimitiveDateTime;

/// Satu baris tabel `master_data_proposals` tanpa item.
#[derive(Debug, sqlx::FromRow)]
pub struct ProposalRow {
    pub id: String,
    pub reference_number: String,
    pub entity_type: String,
    pub action_type: String,
    pub total_items: i32,
    pub status: String,
    pub proposed_by_id: String,
    pub reviewed_by_id: Option<String>,
    pub reviewed_at: Option<PrimitiveDateTime>,
    pub reason: Option<String>,
    pub review_notes: Option<String>,
    pub created_at: PrimitiveDateTime,
    pub updated_at: PrimitiveDateTime,
}

/// Satu baris tabel `master_data_proposal_items`.
#[derive(Debug, sqlx::FromRow)]
pub struct ProposalItemRow {
    pub id: String,
    pub seq_no: i32,
    pub entity_id: Option<String>,
    pub action_type: String,
    pub payload_json: String,
    pub snapshot_json: Option<String>,
}

/// Satu baris tabel `number_sequences`.
#[derive(Debug, sqlx::FromRow)]
pub struct NumberSequenceRow {
    pub last_number: i32,
}
