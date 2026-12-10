use crate::{
    domain::pos_invoice::{PosInvoice, PosInvoiceItem},
    ports::pos_invoice_repository::PosInvoiceRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPosInvoiceQuery {
    pub id: Uuid,
}

pub struct GetPosInvoiceHandler<'a> {
    repo: &'a dyn PosInvoiceRepository,
}

impl<'a> GetPosInvoiceHandler<'a> {
    pub fn new(repo: &'a dyn PosInvoiceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPosInvoiceQuery,
    ) -> Result<(PosInvoice, Vec<PosInvoiceItem>), AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("invoice tidak ditemukan"))
    }
}
