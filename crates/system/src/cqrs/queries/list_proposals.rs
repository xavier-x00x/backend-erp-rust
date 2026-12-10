//! Query daftar proposal dengan paginasi dan filter.

use shared::error::AppError;

use crate::{
    domain::proposal::Proposal,
    ports::proposal_repository::{ProposalFilter, ProposalRepository},
};

/// Batas jumlah baris per halaman bila klien tidak mengirim `limit`.
pub const DEFAULT_LIMIT: u32 = 20;
/// Batas tertinggi yang dilayani, agar satu request tidak menarik semua baris.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar proposal.
pub struct ListProposalsQuery {
    pub page: u32,
    pub limit: u32,
    pub entity_type: Option<String>,
    pub status: Option<String>,
    pub reference_number: Option<String>,
}

/// Hasil daftar beserta `meta` paginasi.
#[derive(Debug)]
pub struct ListProposalsResult {
    pub items: Vec<Proposal>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar proposal.
pub struct ListProposalsHandler<'a> {
    proposals: &'a dyn ProposalRepository,
}

impl<'a> ListProposalsHandler<'a> {
    pub fn new(proposals: &'a dyn ProposalRepository) -> Self {
        Self { proposals }
    }

    pub async fn handle(&self, query: ListProposalsQuery) -> Result<ListProposalsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1) * limit;

        let filter = ProposalFilter {
            entity_type: query.entity_type.map(|value| value.trim().to_uppercase()),
            status: query.status.map(|value| value.trim().to_uppercase()),
            reference_number: query.reference_number,
        };

        let items = self.proposals.list(&filter, limit, offset).await?;
        let total = self.proposals.count(&filter).await?;

        Ok(ListProposalsResult {
            items,
            page,
            limit,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::proposal::{ACTION_CREATE, NewProposalItem},
        ports::testing::FakeProposalRepository,
    };
    use uuid::Uuid;

    fn proposal(entity: &str, reference: &str) -> Proposal {
        Proposal::new(
            reference,
            entity,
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
        .expect("proposal valid")
    }

    #[tokio::test]
    async fn daftar_memfilter_entity_type() {
        let proposals = FakeProposalRepository::new();
        proposals.seed(proposal("PRODUCT", "PRD/2601/00001"));
        proposals.seed(proposal("SUPPLIER", "SUP/2601/00001"));

        let hasil = ListProposalsHandler::new(&proposals)
            .handle(ListProposalsQuery {
                page: 1,
                limit: 20,
                entity_type: Some(" supplier ".into()),
                status: None,
                reference_number: None,
            })
            .await
            .expect("daftar sukses");

        assert_eq!(hasil.total, 1);
        assert_eq!(hasil.items[0].entity_type, "SUPPLIER");
    }

    #[tokio::test]
    async fn limit_di_atas_batas_dipotong() {
        let proposals = FakeProposalRepository::new();

        let hasil = ListProposalsHandler::new(&proposals)
            .handle(ListProposalsQuery {
                page: 0,
                limit: 500,
                entity_type: None,
                status: None,
                reference_number: None,
            })
            .await
            .expect("daftar sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
