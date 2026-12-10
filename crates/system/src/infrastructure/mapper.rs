//! Konversi model database ke entity domain.

use shared::{error::AppError, time_conv::sql_to_ts};
use uuid::Uuid;

use crate::{
    domain::proposal::{Proposal, ProposalItem},
    infrastructure::models::{ProposalItemRow, ProposalRow},
};

impl TryFrom<ProposalRow> for Proposal {
    type Error = AppError;

    fn try_from(row: ProposalRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id proposal")?,
            reference_number: row.reference_number,
            entity_type: row.entity_type,
            action_type: row.action_type,
            total_items: row.total_items,
            status: row.status,
            proposed_by_id: parse_uuid(&row.proposed_by_id, "proposed_by_id proposal")?,
            reviewed_by_id: row
                .reviewed_by_id
                .as_deref()
                .map(|raw| parse_uuid(raw, "reviewed_by_id proposal"))
                .transpose()?,
            reviewed_at: row.reviewed_at.map(sql_to_ts).transpose()?,
            reason: row.reason,
            review_notes: row.review_notes,
            created_at: sql_to_ts(row.created_at)?,
            updated_at: sql_to_ts(row.updated_at)?,
            items: Vec::new(),
        })
    }
}

impl TryFrom<ProposalItemRow> for ProposalItem {
    type Error = AppError;

    fn try_from(row: ProposalItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&row.id, "id item proposal")?,
            seq_no: row.seq_no,
            entity_id: row
                .entity_id
                .as_deref()
                .map(|raw| parse_uuid(raw, "entity_id item proposal"))
                .transpose()?,
            action_type: row.action_type,
            payload_json: row.payload_json,
            snapshot_json: row.snapshot_json,
        })
    }
}

fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("{field} pada database tidak valid")))
}
