//! Implementasi palsu untuk test unit tanpa database.

use std::sync::Mutex;

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::proposal::Proposal,
    ports::{
        number_sequence_repository::NumberSequenceRepository,
        proposal_processor::ProposalProcessor,
        proposal_repository::{ProposalFilter, ProposalRepository},
    },
};

/// Repository proposal in-memory.
#[derive(Default)]
pub struct FakeProposalRepository {
    proposals: Mutex<Vec<Proposal>>,
}

impl FakeProposalRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.proposals
            .lock()
            .expect("mutex test tidak poison")
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn seed(&self, proposal: Proposal) {
        self.proposals
            .lock()
            .expect("mutex test tidak poison")
            .push(proposal);
    }
}

#[async_trait::async_trait]
impl ProposalRepository for FakeProposalRepository {
    async fn create(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        proposal: &Proposal,
    ) -> Result<(), AppError> {
        let mut proposals = self.proposals.lock().expect("mutex test tidak poison");

        if proposals
            .iter()
            .any(|lain| lain.reference_number == proposal.reference_number)
        {
            return Err(AppError::conflict("nomor referensi proposal sudah dipakai"));
        }

        proposals.push(proposal.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Proposal>, AppError> {
        let proposals = self.proposals.lock().expect("mutex test tidak poison");

        Ok(proposals.iter().find(|proposal| proposal.id == id).cloned())
    }

    async fn update_review(&self, proposal: &Proposal) -> Result<(), AppError> {
        let mut proposals = self.proposals.lock().expect("mutex test tidak poison");
        let slot = proposals
            .iter_mut()
            .find(|lain| lain.id == proposal.id)
            .ok_or_else(|| AppError::not_found("proposal tidak ditemukan"))?;

        *slot = proposal.clone();
        Ok(())
    }

    async fn list(
        &self,
        filter: &ProposalFilter,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Proposal>, AppError> {
        let proposals = self.proposals.lock().expect("mutex test tidak poison");

        let mut hasil: Vec<Proposal> = proposals
            .iter()
            .filter(|proposal| {
                filter
                    .entity_type
                    .as_deref()
                    .is_none_or(|tipe| proposal.entity_type == tipe)
            })
            .filter(|proposal| {
                filter
                    .status
                    .as_deref()
                    .is_none_or(|status| proposal.status == status)
            })
            .filter(|proposal| {
                filter.reference_number.as_deref().is_none_or(|kata| {
                    proposal
                        .reference_number
                        .to_lowercase()
                        .contains(&kata.to_lowercase())
                })
            })
            .cloned()
            .collect();

        hasil.sort_by_key(|proposal| std::cmp::Reverse(proposal.created_at));
        Ok(hasil
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect())
    }

    async fn count(&self, filter: &ProposalFilter) -> Result<u64, AppError> {
        Ok(self.list(filter, u32::MAX, 0).await?.len() as u64)
    }
}

/// Penerbit nomor urut in-memory yang menaikkan hitungan per prefix+period.
#[derive(Default)]
pub struct FakeNumberSequenceRepository {
    counters: Mutex<Vec<(String, String, i32)>>,
}

impl FakeNumberSequenceRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl NumberSequenceRepository for FakeNumberSequenceRepository {
    async fn next_number(
        &self,
        _uow: &mut shared::uow::UnitOfWork<'_>,
        prefix: &str,
        period: &str,
    ) -> Result<i32, AppError> {
        let mut counters = self.counters.lock().expect("mutex test tidak poison");

        match counters
            .iter_mut()
            .find(|(p, pr, _)| p == prefix && pr == period)
        {
            Some((_, _, nomor)) => {
                *nomor += 1;
                Ok(*nomor)
            }
            None => {
                counters.push((prefix.to_string(), period.to_string(), 1));
                Ok(1)
            }
        }
    }
}

/// Pemroses palsu yang mencatat panggilan, untuk menguji alur pengajuan.
#[derive(Default)]
pub struct FakeProcessor {
    executed: Mutex<Vec<String>>,
}

impl FakeProcessor {
    pub fn calls(&self) -> Vec<String> {
        self.executed
            .lock()
            .expect("mutex test tidak poison")
            .clone()
    }
}

#[async_trait::async_trait]
impl ProposalProcessor for FakeProcessor {
    async fn format_payload(
        &self,
        _action_type: &str,
        raw_payload: &str,
    ) -> Result<String, AppError> {
        Ok(raw_payload.trim().to_string())
    }

    async fn execute_create(&self, payload_json: &str) -> Result<(), AppError> {
        self.executed
            .lock()
            .expect("mutex test tidak poison")
            .push(format!("CREATE {payload_json}"));
        Ok(())
    }

    async fn execute_update(&self, entity_id: Uuid, payload_json: &str) -> Result<(), AppError> {
        self.executed
            .lock()
            .expect("mutex test tidak poison")
            .push(format!("UPDATE {entity_id} {payload_json}"));
        Ok(())
    }

    async fn execute_delete(&self, entity_id: Uuid) -> Result<(), AppError> {
        self.executed
            .lock()
            .expect("mutex test tidak poison")
            .push(format!("DELETE {entity_id}"));
        Ok(())
    }

    async fn snapshot(&self, entity_id: Uuid) -> Result<Option<String>, AppError> {
        Ok(Some(format!(r#"{{"id":"{entity_id}"}}"#)))
    }
}
