//! Command pengajuan proposal (maker).

use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

use crate::{
    domain::proposal::{
        ACTION_DELETE, ACTION_UPDATE, NewProposalItem, Proposal, ensure_action, entity_prefix,
        format_reference_number, normalize_entity_type, period_of,
    },
    ports::{
        number_sequence_repository::NumberSequenceRepository, proposal_processor::ProposalRegistry,
        proposal_repository::ProposalRepository,
    },
};

/// Satu item yang diajukan.
pub struct SubmitItem {
    pub entity_id: Option<Uuid>,
    /// `None` berarti memakai `action_type` milik proposal.
    pub action_type: Option<String>,
    pub payload_json: String,
}

/// Niat mengajukan proposal baru.
pub struct SubmitProposalCommand {
    pub entity_type: String,
    pub action_type: String,
    pub proposed_by_id: Uuid,
    pub reason: Option<String>,
    pub items: Vec<SubmitItem>,
}

/// Penanganan command pengajuan proposal.
pub struct SubmitProposalHandler<'a> {
    proposals: &'a dyn ProposalRepository,
    sequences: &'a dyn NumberSequenceRepository,
    registry: &'a ProposalRegistry,
}

impl<'a> SubmitProposalHandler<'a> {
    pub fn new(
        proposals: &'a dyn ProposalRepository,
        sequences: &'a dyn NumberSequenceRepository,
        registry: &'a ProposalRegistry,
    ) -> Self {
        Self {
            proposals,
            sequences,
            registry,
        }
    }

    /// Membuat nomor referensi, merapikan payload, lalu menyimpan proposal.
    ///
    /// Snapshot hanya diambil untuk `UPDATE` dan `DELETE`, karena hanya dua
    /// aksi itu yang mengubah data yang sudah ada.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: SubmitProposalCommand,
    ) -> Result<Proposal, AppError> {
        let entity_type = normalize_entity_type(&cmd.entity_type)
            .map_err(|err| AppError::validation(err.to_string()))?;
        let processor = self.registry.get(&entity_type)?;

        let mut items = Vec::with_capacity(cmd.items.len());
        for item in cmd.items {
            let action = item.action_type.as_deref().unwrap_or(&cmd.action_type);
            let action =
                ensure_action(action).map_err(|err| AppError::validation(err.to_string()))?;

            let payload_json = if action == ACTION_DELETE {
                item.payload_json
            } else {
                processor
                    .format_payload(&action, &item.payload_json)
                    .await?
            };

            let snapshot_json = match (action.as_str(), item.entity_id) {
                (ACTION_UPDATE | ACTION_DELETE, Some(id)) => processor.snapshot(id).await?,
                _ => None,
            };

            items.push(NewProposalItem {
                entity_id: item.entity_id,
                action_type: action,
                payload_json,
                snapshot_json,
            });
        }

        let prefix = entity_prefix(&entity_type);
        let period = period_of(Timestamp::now());
        let nomor = self.sequences.next_number(uow, &prefix, &period).await?;
        let reference_number = format_reference_number(&prefix, &period, nomor);

        let proposal = Proposal::new(
            reference_number,
            &entity_type,
            &cmd.action_type,
            cmd.proposed_by_id,
            cmd.reason,
            items,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.proposals.create(uow, &proposal).await?;

        Ok(proposal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::proposal::{ACTION_CREATE, STATUS_PENDING},
        ports::testing::{FakeNumberSequenceRepository, FakeProcessor, FakeProposalRepository},
    };
    use std::sync::Arc;

    fn registry() -> (ProposalRegistry, Arc<FakeProcessor>) {
        let processor = Arc::new(FakeProcessor::default());
        let mut registry = ProposalRegistry::new();
        registry.register("PRODUCT", processor.clone());

        (registry, processor)
    }

    fn command() -> SubmitProposalCommand {
        SubmitProposalCommand {
            entity_type: " PRODUCT ".into(),
            action_type: ACTION_CREATE.into(),
            proposed_by_id: Uuid::now_v7(),
            reason: Some("tambah produk".into()),
            items: vec![SubmitItem {
                entity_id: None,
                action_type: None,
                payload_json: r#"{"sku":"SKU-1"}"#.into(),
            }],
        }
    }

    #[tokio::test]
    async fn pengajuan_menyimpan_proposal_dengan_nomor_referensi() {
        let proposals = FakeProposalRepository::new();
        let sequences = FakeNumberSequenceRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let (registry, processor) = registry();

        let proposal = SubmitProposalHandler::new(&proposals, &sequences, &registry)
            .handle(&mut uow, command())
            .await
            .expect("pengajuan harus sukses");

        assert!(proposal.reference_number.starts_with("PRD/"));
        assert_eq!(proposal.status, STATUS_PENDING);
        assert_eq!(proposal.entity_type, "PRODUCT");
        assert_eq!(proposal.total_items, 1);
        assert_eq!(proposals.len(), 1);
        assert!(
            processor.calls().is_empty(),
            "item belum dijalankan saat pengajuan"
        );
    }

    #[tokio::test]
    async fn pengajuan_kedua_mendapat_nomor_berikutnya() {
        let proposals = FakeProposalRepository::new();
        let sequences = FakeNumberSequenceRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let (registry, _) = registry();
        let handler = SubmitProposalHandler::new(&proposals, &sequences, &registry);

        let pertama = handler
            .handle(&mut uow, command())
            .await
            .expect("pengajuan sukses");
        let kedua = handler
            .handle(&mut uow, command())
            .await
            .expect("pengajuan sukses");

        assert!(pertama.reference_number.ends_with("/00001"));
        assert!(kedua.reference_number.ends_with("/00002"));
    }

    #[tokio::test]
    async fn update_mengambil_snapshot_data_lama() {
        let proposals = FakeProposalRepository::new();
        let sequences = FakeNumberSequenceRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let (registry, _) = registry();
        let entity_id = Uuid::now_v7();
        let mut cmd = command();
        cmd.action_type = ACTION_UPDATE.into();
        cmd.items = vec![SubmitItem {
            entity_id: Some(entity_id),
            action_type: None,
            payload_json: r#"{"sku":"SKU-2"}"#.into(),
        }];

        let proposal = SubmitProposalHandler::new(&proposals, &sequences, &registry)
            .handle(&mut uow, cmd)
            .await
            .expect("pengajuan update sukses");

        assert_eq!(proposal.items[0].entity_id, Some(entity_id));
        assert_eq!(
            proposal.items[0].snapshot_json.as_deref(),
            Some(format!(r#"{{"id":"{entity_id}"}}"#).as_str())
        );
    }

    #[tokio::test]
    async fn entity_tanpa_pemroses_ditolak() {
        let proposals = FakeProposalRepository::new();
        let sequences = FakeNumberSequenceRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let (registry, _) = registry();
        let mut cmd = command();
        cmd.entity_type = "CUSTOMER".into();

        let err = SubmitProposalHandler::new(&proposals, &sequences, &registry)
            .handle(&mut uow, cmd)
            .await
            .expect_err("entity tanpa pemroses harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert!(proposals.is_empty());
    }

    #[tokio::test]
    async fn payload_bukan_json_ditolak_sebelum_disimpan() {
        let proposals = FakeProposalRepository::new();
        let sequences = FakeNumberSequenceRepository::new();
        let mut uow = shared::uow::UnitOfWork::test_unit_of_work().await;
        let (registry, _) = registry();
        let mut cmd = command();
        cmd.items[0].payload_json = "bukan json".into();

        let err = SubmitProposalHandler::new(&proposals, &sequences, &registry)
            .handle(&mut uow, cmd)
            .await
            .expect_err("payload rusak harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert!(proposals.is_empty());
    }
}
