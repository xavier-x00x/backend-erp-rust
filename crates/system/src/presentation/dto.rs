//! DTO HTTP modul system. Terpisah dari entity domain.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::proposal::{Proposal, ProposalItem};

/// Body `POST /api/v1/system/proposals`.
#[derive(Debug, Deserialize, Validate)]
pub struct SubmitProposalRequest {
    #[validate(length(
        min = 1,
        max = 30,
        message = "entity_type wajib diisi, maksimal 30 karakter"
    ))]
    pub entity_type: String,
    #[validate(length(
        min = 1,
        max = 10,
        message = "action_type wajib diisi, maksimal 10 karakter"
    ))]
    pub action_type: String,
    #[validate(length(max = 5000, message = "alasan maksimal 5000 karakter"))]
    pub reason: Option<String>,
    #[validate(length(min = 1, message = "proposal minimal memiliki satu item"))]
    pub items: Vec<SubmitProposalItemRequest>,
}

/// Satu item di body pengajuan.
#[derive(Debug, Deserialize, Serialize)]
pub struct SubmitProposalItemRequest {
    pub entity_id: Option<Uuid>,
    /// Kosong berarti mengikuti `action_type` proposal.
    pub action_type: Option<String>,
    pub payload_json: String,
}

/// Query string `GET /api/v1/system/proposals`.
#[derive(Debug, Deserialize)]
pub struct ListProposalsParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub entity_type: Option<String>,
    pub status: Option<String>,
    pub reference_number: Option<String>,
}

/// Satu item di response proposal.
#[derive(Debug, Serialize)]
pub struct ProposalItemResponse {
    pub id: Uuid,
    pub seq_no: i32,
    pub entity_id: Option<Uuid>,
    pub action_type: String,
    pub payload_json: String,
    pub snapshot_json: Option<String>,
}

impl From<&ProposalItem> for ProposalItemResponse {
    fn from(item: &ProposalItem) -> Self {
        Self {
            id: item.id,
            seq_no: item.seq_no,
            entity_id: item.entity_id,
            action_type: item.action_type.clone(),
            payload_json: item.payload_json.clone(),
            snapshot_json: item.snapshot_json.clone(),
        }
    }
}

/// Bentuk proposal di response. Waktu dikirim sebagai string RFC 3339 (UTC).
#[derive(Debug, Serialize)]
pub struct ProposalResponse {
    pub id: Uuid,
    pub reference_number: String,
    pub entity_type: String,
    pub action_type: String,
    pub total_items: i32,
    pub status: String,
    pub proposed_by_id: Uuid,
    pub reviewed_by_id: Option<Uuid>,
    pub reviewed_at: Option<String>,
    pub reason: Option<String>,
    pub review_notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub items: Vec<ProposalItemResponse>,
}

impl From<&Proposal> for ProposalResponse {
    fn from(proposal: &Proposal) -> Self {
        Self {
            id: proposal.id,
            reference_number: proposal.reference_number.clone(),
            entity_type: proposal.entity_type.clone(),
            action_type: proposal.action_type.clone(),
            total_items: proposal.total_items,
            status: proposal.status.clone(),
            proposed_by_id: proposal.proposed_by_id,
            reviewed_by_id: proposal.reviewed_by_id,
            reviewed_at: proposal.reviewed_at.map(|ts| ts.to_string()),
            reason: proposal.reason.clone(),
            review_notes: proposal.review_notes.clone(),
            created_at: proposal.created_at.to_string(),
            updated_at: proposal.updated_at.to_string(),
            items: proposal
                .items
                .iter()
                .map(ProposalItemResponse::from)
                .collect(),
        }
    }
}

/// Body `POST /api/v1/system/admin/import`.
#[derive(Debug, Deserialize, Validate)]
pub struct DirectImportRequest {
    #[validate(length(min = 1, max = 30, message = "entity_type wajib diisi"))]
    pub entity_type: String,
    #[validate(length(min = 1, max = 10, message = "action_type wajib diisi"))]
    pub action_type: String,
    #[validate(length(min = 1, message = "payloads minimal satu"))]
    pub payloads: Vec<serde_json::Value>,
}

/// Hasil impor langsung: berapa berhasil, berapa gagal, dan pesan gagalnya.
#[derive(Debug, Serialize)]
pub struct DirectImportResponse {
    pub success_count: u32,
    pub error_count: u32,
    pub total: usize,
    pub errors: Vec<String>,
}
