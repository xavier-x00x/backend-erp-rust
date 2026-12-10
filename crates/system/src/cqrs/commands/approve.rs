//! Command persetujuan proposal (checker).
//!
//! Item dijalankan berurutan lewat pemroses milik modul pemilik data. Bila satu
//! item gagal, proposal tetap `PENDING` agar bisa diperbaiki lalu disetujui
//! ulang. Item yang sudah berhasil tidak dibatalkan (tidak ada transaksi lintas
//! modul); kegagalan di tengah harus diperiksa manual.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::proposal::{ACTION_CREATE, ACTION_DELETE, ACTION_UPDATE, Proposal},
    ports::{proposal_processor::ProposalRegistry, proposal_repository::ProposalRepository},
};

/// Niat menyetujui satu proposal.
pub struct ApproveProposalCommand {
    pub proposal_id: Uuid,
    pub reviewed_by_id: Uuid,
}

/// Penanganan command persetujuan.
pub struct ApproveProposalHandler<'a> {
    proposals: &'a dyn ProposalRepository,
    registry: &'a ProposalRegistry,
}

impl<'a> ApproveProposalHandler<'a> {
    pub fn new(proposals: &'a dyn ProposalRepository, registry: &'a ProposalRegistry) -> Self {
        Self {
            proposals,
            registry,
        }
    }

    /// Menjalankan semua item lalu menandai proposal `APPROVED`.
    pub async fn handle(&self, cmd: ApproveProposalCommand) -> Result<Proposal, AppError> {
        let mut proposal = self
            .proposals
            .find_by_id(cmd.proposal_id)
            .await?
            .ok_or_else(|| AppError::not_found("proposal tidak ditemukan"))?;

        proposal
            .ensure_pending()
            .map_err(|_| AppError::conflict("proposal sudah diproses"))?;

        let processor = self.registry.get(&proposal.entity_type)?;

        for item in &proposal.items {
            match item.action_type.as_str() {
                ACTION_CREATE => processor.execute_create(&item.payload_json).await?,
                ACTION_UPDATE => {
                    let id = item
                        .entity_id
                        .ok_or_else(|| AppError::validation("item UPDATE tanpa entity_id"))?;
                    processor.execute_update(id, &item.payload_json).await?;
                }
                ACTION_DELETE => {
                    let id = item
                        .entity_id
                        .ok_or_else(|| AppError::validation("item DELETE tanpa entity_id"))?;
                    processor.execute_delete(id).await?;
                }
                lain => {
                    return Err(AppError::validation(format!(
                        "action_type {lain} tidak dikenal"
                    )));
                }
            }
        }

        proposal.approve(cmd.reviewed_by_id);
        self.proposals.update_review(&proposal).await?;

        Ok(proposal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::proposal::{ACTION_CREATE, NewProposalItem, STATUS_APPROVED, STATUS_PENDING},
        ports::testing::{FakeProcessor, FakeProposalRepository},
    };
    use std::sync::Arc;

    async fn siapkan() -> (
        FakeProposalRepository,
        ProposalRegistry,
        Arc<FakeProcessor>,
        Proposal,
    ) {
        let proposals = FakeProposalRepository::new();
        let processor = Arc::new(FakeProcessor::default());
        let mut registry = ProposalRegistry::new();
        registry.register("PRODUCT", processor.clone());

        let proposal = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
            ACTION_CREATE,
            Uuid::now_v7(),
            None,
            vec![
                NewProposalItem {
                    entity_id: None,
                    action_type: ACTION_CREATE.into(),
                    payload_json: r#"{"sku":"SKU-1"}"#.into(),
                    snapshot_json: None,
                },
                NewProposalItem {
                    entity_id: None,
                    action_type: ACTION_CREATE.into(),
                    payload_json: r#"{"sku":"SKU-2"}"#.into(),
                    snapshot_json: None,
                },
            ],
        )
        .expect("proposal valid");
        proposals.seed(proposal.clone());

        (proposals, registry, processor, proposal)
    }

    #[tokio::test]
    async fn persetujuan_menjalankan_semua_item_dan_menandai_approved() {
        let (proposals, registry, processor, proposal) = siapkan().await;
        let reviewer = Uuid::now_v7();

        let hasil = ApproveProposalHandler::new(&proposals, &registry)
            .handle(ApproveProposalCommand {
                proposal_id: proposal.id,
                reviewed_by_id: reviewer,
            })
            .await
            .expect("persetujuan harus sukses");

        assert_eq!(hasil.status, STATUS_APPROVED);
        assert_eq!(hasil.reviewed_by_id, Some(reviewer));
        assert_eq!(
            processor.calls(),
            vec![
                r#"CREATE {"sku":"SKU-1"}"#.to_string(),
                r#"CREATE {"sku":"SKU-2"}"#.to_string()
            ]
        );

        let tersimpan = proposals
            .find_by_id(proposal.id)
            .await
            .expect("query sukses")
            .expect("proposal ada");
        assert_eq!(tersimpan.status, STATUS_APPROVED);
    }

    #[tokio::test]
    async fn persetujuan_kedua_ditolak_conflict() {
        let (proposals, registry, _, proposal) = siapkan().await;
        let handler = ApproveProposalHandler::new(&proposals, &registry);

        handler
            .handle(ApproveProposalCommand {
                proposal_id: proposal.id,
                reviewed_by_id: Uuid::now_v7(),
            })
            .await
            .expect("persetujuan pertama sukses");

        let err = handler
            .handle(ApproveProposalCommand {
                proposal_id: proposal.id,
                reviewed_by_id: Uuid::now_v7(),
            })
            .await
            .expect_err("persetujuan kedua harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(
            proposals
                .find_by_id(proposal.id)
                .await
                .expect("query sukses")
                .expect("proposal ada")
                .status,
            STATUS_APPROVED
        );
    }

    #[tokio::test]
    async fn proposal_tidak_ada_menghasilkan_not_found() {
        let (proposals, registry, _, _) = siapkan().await;

        let err = ApproveProposalHandler::new(&proposals, &registry)
            .handle(ApproveProposalCommand {
                proposal_id: Uuid::now_v7(),
                reviewed_by_id: Uuid::now_v7(),
            })
            .await
            .expect_err("proposal tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[tokio::test]
    async fn entity_tanpa_pemroses_gagal_dan_proposal_tetap_pending() {
        let (proposals, registry, _, _) = siapkan().await;
        let proposal = Proposal::new(
            "PRD/2601/00002",
            "CUSTOMER",
            ACTION_CREATE,
            Uuid::now_v7(),
            None,
            vec![NewProposalItem {
                entity_id: None,
                action_type: ACTION_CREATE.into(),
                payload_json: "{}".into(),
                snapshot_json: None,
            }],
        )
        .expect("proposal valid");
        proposals.seed(proposal.clone());

        let err = ApproveProposalHandler::new(&proposals, &registry)
            .handle(ApproveProposalCommand {
                proposal_id: proposal.id,
                reviewed_by_id: Uuid::now_v7(),
            })
            .await
            .expect_err("entity tanpa pemroses harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(
            proposals
                .find_by_id(proposal.id)
                .await
                .expect("query sukses")
                .expect("proposal ada")
                .status,
            STATUS_PENDING
        );
    }
}
