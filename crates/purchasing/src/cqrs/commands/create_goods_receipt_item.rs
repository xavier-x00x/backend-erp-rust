use crate::domain::goods_receipt_item::GoodsReceiptItem;
use crate::ports::goods_receipt_item_repository::GoodsReceiptItemRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateGoodsReceiptItemCommand {
    pub goods_receipt_id: Uuid,
    pub purchase_order_item_id: Option<Uuid>,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub rejected_quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
    pub reject_reason: Option<String>,
}

pub struct CreateGoodsReceiptItemHandler<'a> {
    repo: &'a dyn GoodsReceiptItemRepository,
}

impl<'a> CreateGoodsReceiptItemHandler<'a> {
    pub fn new(repo: &'a dyn GoodsReceiptItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreateGoodsReceiptItemCommand,
    ) -> Result<GoodsReceiptItem, AppError> {
        let item = GoodsReceiptItem::new_with_po_item(
            cmd.goods_receipt_id,
            cmd.purchase_order_item_id,
            cmd.product_id,
            cmd.quantity.clone(),
            cmd.rejected_quantity.clone(),
            cmd.unit_price,
            cmd.total_price,
            cmd.reject_reason,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo
            .ensure_within_order(
                cmd.goods_receipt_id,
                cmd.purchase_order_item_id,
                cmd.product_id,
                cmd.quantity,
                cmd.rejected_quantity,
            )
            .await?;

        self.repo.create(&item).await?;

        Ok(item)
    }
}
