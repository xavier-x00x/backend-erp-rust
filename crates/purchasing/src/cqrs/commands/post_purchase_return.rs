use crate::{
    domain::purchase_return::PurchaseReturn,
    ports::purchase_return_repository::PurchaseReturnRepository,
};
use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

pub struct PostPurchaseReturnCommand {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
}

pub struct PostPurchaseReturnHandler<'a> {
    repo: &'a dyn PurchaseReturnRepository,
}

impl<'a> PostPurchaseReturnHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseReturnRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: PostPurchaseReturnCommand) -> Result<PurchaseReturn, AppError> {
        let mut purchase_return = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("retur pembelian tidak ditemukan"))?;

        let items = self.repo.list_items(purchase_return.id).await?;
        if items.is_empty() {
            return Err(AppError::validation("retur belum punya baris"));
        }

        purchase_return
            .post(cmd.user_id, Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.repo.post(&purchase_return, &items).await?;

        Ok(purchase_return)
    }
}
