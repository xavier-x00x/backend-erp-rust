use crate::{
    domain::purchase_return::{PurchaseReturn, PurchaseReturnItem},
    ports::purchase_return_repository::PurchaseReturnRepository,
};
use shared::error::AppError;
use uuid::Uuid;

pub struct GetPurchaseReturnQuery {
    pub id: Uuid,
}

/// Retur beserta barisnya.
#[derive(serde::Serialize)]
pub struct PurchaseReturnDetail {
    pub purchase_return: PurchaseReturn,
    pub items: Vec<PurchaseReturnItem>,
}

pub struct GetPurchaseReturnHandler<'a> {
    repo: &'a dyn PurchaseReturnRepository,
}

impl<'a> GetPurchaseReturnHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseReturnRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: GetPurchaseReturnQuery,
    ) -> Result<PurchaseReturnDetail, AppError> {
        let purchase_return = self
            .repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("retur pembelian tidak ditemukan"))?;
        let items = self.repo.list_items(purchase_return.id).await?;

        Ok(PurchaseReturnDetail {
            purchase_return,
            items,
        })
    }
}
