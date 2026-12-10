use crate::{
    domain::purchase_return::PurchaseReturn,
    ports::purchase_return_repository::PurchaseReturnRepository,
};
use shared::error::AppError;

pub const DEFAULT_LIMIT: u32 = 50;

pub struct ListPurchaseReturnsQuery {
    pub limit: u32,
    pub offset: u32,
}

pub struct ListPurchaseReturnsHandler<'a> {
    repo: &'a dyn PurchaseReturnRepository,
}

impl<'a> ListPurchaseReturnsHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseReturnRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListPurchaseReturnsQuery,
    ) -> Result<Vec<PurchaseReturn>, AppError> {
        self.repo.list(query.limit, query.offset).await
    }
}
