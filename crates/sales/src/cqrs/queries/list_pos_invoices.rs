use crate::{domain::pos_invoice::PosInvoice, ports::pos_invoice_repository::PosInvoiceRepository};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 20;

pub struct ListPosInvoicesQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPosInvoicesHandler<'a> {
    repo: &'a dyn PosInvoiceRepository,
}

impl<'a> ListPosInvoicesHandler<'a> {
    pub fn new(repo: &'a dyn PosInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListPosInvoicesQuery) -> Result<Vec<PosInvoice>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
