//! Implementasi [`ProposalRepository`] dengan sqlx dan MySQL.

use shared::{
    error::{AppError, map_unique_violation},
    time_conv::ts_to_sql,
};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::{
    domain::proposal::Proposal,
    infrastructure::models::{ProposalItemRow, ProposalRow},
    ports::proposal_repository::{ProposalFilter, ProposalRepository},
};

const COLUMNS: &str = "id, reference_number, entity_type, action_type, total_items, status, \
     proposed_by_id, reviewed_by_id, reviewed_at, reason, review_notes, created_at, updated_at";

const FILTER: &str = "WHERE entity_type = COALESCE(?, entity_type) \
     AND status = COALESCE(?, status) \
     AND reference_number LIKE COALESCE(?, reference_number)";

/// Repository proposal berbasis pool MySQL bersama.
pub struct SqlxProposalRepository {
    pool: MySqlPool,
}

impl SqlxProposalRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn reference_pattern(filter: &ProposalFilter) -> Option<String> {
        filter
            .reference_number
            .as_ref()
            .map(|value| format!("%{}%", value.trim()))
    }
}

#[async_trait::async_trait]
impl ProposalRepository for SqlxProposalRepository {
    async fn create(&self, proposal: &Proposal) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            "INSERT INTO master_data_proposals (id, reference_number, entity_type, action_type, \
             total_items, status, proposed_by_id, reviewed_by_id, reviewed_at, reason, \
             review_notes, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, NULL, NULL, ?, NULL, ?, ?)",
        )
        .bind(proposal.id.to_string())
        .bind(&proposal.reference_number)
        .bind(&proposal.entity_type)
        .bind(&proposal.action_type)
        .bind(proposal.total_items)
        .bind(&proposal.status)
        .bind(proposal.proposed_by_id.to_string())
        .bind(&proposal.reason)
        .bind(ts_to_sql(proposal.created_at))
        .bind(ts_to_sql(proposal.updated_at))
        .execute(&mut *tx)
        .await
        .map_err(|err| map_unique_violation(err, "nomor referensi proposal sudah dipakai"))?;

        for item in &proposal.items {
            sqlx::query(
                "INSERT INTO master_data_proposal_items (id, proposal_id, seq_no, entity_id, \
                 action_type, payload_json, snapshot_json, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(item.id.to_string())
            .bind(proposal.id.to_string())
            .bind(item.seq_no)
            .bind(item.entity_id.map(|id| id.to_string()))
            .bind(&item.action_type)
            .bind(&item.payload_json)
            .bind(&item.snapshot_json)
            .bind(ts_to_sql(proposal.created_at))
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Proposal>, AppError> {
        let Some(row) = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM master_data_proposals WHERE id = ?"
        )))
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?
        else {
            return Ok(None);
        };

        let mut proposal: Proposal = row.try_into()?;

        let items = sqlx::query_as::<_, ProposalItemRow>(
            "SELECT id, seq_no, entity_id, action_type, payload_json, snapshot_json \
             FROM master_data_proposal_items WHERE proposal_id = ? ORDER BY seq_no ASC",
        )
        .bind(id.to_string())
        .fetch_all(&self.pool)
        .await?;

        proposal.items = items
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<_>, AppError>>()?;

        Ok(Some(proposal))
    }

    async fn update_review(&self, proposal: &Proposal) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE master_data_proposals SET status = ?, reviewed_by_id = ?, reviewed_at = ?, \
             review_notes = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&proposal.status)
        .bind(proposal.reviewed_by_id.map(|id| id.to_string()))
        .bind(proposal.reviewed_at.map(ts_to_sql))
        .bind(&proposal.review_notes)
        .bind(ts_to_sql(proposal.updated_at))
        .bind(proposal.id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("proposal tidak ditemukan"));
        }

        Ok(())
    }

    async fn list(
        &self,
        filter: &ProposalFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Proposal>, AppError> {
        let query = format!(
            "SELECT {COLUMNS} FROM master_data_proposals {FILTER} \
             ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?"
        );
        let pola = Self::reference_pattern(filter);

        let rows = sqlx::query_as::<_, ProposalRow>(sqlx::AssertSqlSafe(query))
            .bind(filter.entity_type.as_deref())
            .bind(filter.status.as_deref())
            .bind(pola.as_deref())
            .bind(i64::from(limit))
            .bind(i64::from(offset))
            .fetch_all(&self.pool)
            .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn count(&self, filter: &ProposalFilter) -> Result<u64, AppError> {
        let query = format!("SELECT CAST(COUNT(*) AS SIGNED) FROM master_data_proposals {FILTER}");
        let pola = Self::reference_pattern(filter);

        let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
            .bind(filter.entity_type.as_deref())
            .bind(filter.status.as_deref())
            .bind(pola.as_deref())
            .fetch_one(&self.pool)
            .await?;

        Ok(total as u64)
    }
}
