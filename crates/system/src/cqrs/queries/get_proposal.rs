//! Query detail satu proposal.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::proposal::Proposal, ports::proposal_repository::ProposalRepository};

/// Niat membaca satu proposal.
pub struct GetProposalQuery {
    pub id: Uuid,
}

/// Penanganan query detail proposal.
pub struct GetProposalHandler<'a> {
    proposals: &'a dyn ProposalRepository,
}

impl<'a> GetProposalHandler<'a> {
    pub fn new(proposals: &'a dyn ProposalRepository) -> Self {
        Self { proposals }
    }

    pub async fn handle(&self, query: GetProposalQuery) -> Result<Proposal, AppError> {
        self.proposals
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("proposal tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::proposal::{ACTION_CREATE, NewProposalItem},
        ports::testing::FakeProposalRepository,
    };

    #[tokio::test]
    async fn detail_proposal_mengembalikan_item() {
        let proposals = FakeProposalRepository::new();
        let proposal = Proposal::new(
            "PRD/2601/00001",
            "PRODUCT",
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

        let hasil = GetProposalHandler::new(&proposals)
            .handle(GetProposalQuery { id: proposal.id })
            .await
            .expect("detail harus sukses");

        assert_eq!(hasil.id, proposal.id);
        assert_eq!(hasil.items.len(), 1);
    }

    #[tokio::test]
    async fn proposal_tidak_ada_menghasilkan_not_found() {
        let proposals = FakeProposalRepository::new();

        let err = GetProposalHandler::new(&proposals)
            .handle(GetProposalQuery { id: Uuid::now_v7() })
            .await
            .expect_err("proposal tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
