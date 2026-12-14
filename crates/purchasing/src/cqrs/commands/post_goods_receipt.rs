use crate::{
    domain::goods_receipt::GoodsReceipt,
    ports::{
        goods_receipt_item_repository::GoodsReceiptItemRepository,
        goods_receipt_repository::GoodsReceiptRepository,
    },
};
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct PostGoodsReceiptCommand {
    pub id: Uuid,
}

pub struct PostGoodsReceiptHandler<'a> {
    receipts: &'a dyn GoodsReceiptRepository,
    items: &'a dyn GoodsReceiptItemRepository,
}

impl<'a> PostGoodsReceiptHandler<'a> {
    pub fn new(
        receipts: &'a dyn GoodsReceiptRepository,
        items: &'a dyn GoodsReceiptItemRepository,
    ) -> Self {
        Self { receipts, items }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: PostGoodsReceiptCommand,
    ) -> Result<GoodsReceipt, AppError> {
        let mut receipt = self
            .receipts
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("penerimaan barang tidak ditemukan"))?;

        let items = self.items.list(Some(receipt.id), u32::MAX, 0).await?;
        if items.is_empty() {
            return Err(AppError::validation("penerimaan belum punya baris"));
        }

        receipt
            .receive(Timestamp::now())
            .map_err(|err| AppError::conflict(err.to_string()))?;

        self.receipts.post(uow, &receipt, &items).await?;

        Ok(receipt)
    }
}
