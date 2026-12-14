use crate::{
    domain::{goods_receipt::GoodsReceipt, goods_receipt_item::GoodsReceiptItem},
    ports::goods_receipt_repository::GoodsReceiptRepository,
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Satu baris penerimaan langsung.
pub struct DirectGoodsReceiptItem {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
}

/// Penerimaan barang tanpa purchase order.
pub struct CreateDirectGoodsReceiptCommand {
    pub supplier_id: Uuid,
    pub warehouse_id: Uuid,
    pub reference_number: String,
    pub received_by: Option<Uuid>,
    pub notes: Option<String>,
    pub items: Vec<DirectGoodsReceiptItem>,
}

pub struct CreateDirectGoodsReceiptHandler<'a> {
    repo: &'a dyn GoodsReceiptRepository,
}

impl<'a> CreateDirectGoodsReceiptHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateDirectGoodsReceiptCommand,
    ) -> Result<GoodsReceipt, AppError> {
        if cmd.items.is_empty() {
            return Err(AppError::validation(
                "penerimaan harus punya minimal satu baris",
            ));
        }

        let receipt = GoodsReceipt::new_direct(
            cmd.supplier_id,
            cmd.reference_number,
            cmd.warehouse_id,
            cmd.received_by,
            cmd.notes,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        let mut items = Vec::with_capacity(cmd.items.len());
        for item in cmd.items {
            let total_price = item.unit_price.clone() * item.quantity.clone();
            items.push(
                GoodsReceiptItem::new(
                    receipt.id,
                    item.product_id,
                    item.quantity,
                    item.unit_price,
                    total_price,
                )
                .map_err(|err| AppError::validation(err.to_string()))?,
            );
        }

        self.repo.create_with_items(uow, &receipt, &items).await?;

        Ok(receipt)
    }
}
