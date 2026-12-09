use crate::domain::goods_receipt_item::GoodsReceiptItem;
use crate::ports::goods_receipt_item_repository::GoodsReceiptItemRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateGoodsReceiptItemCommand {
    pub goods_receipt_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price: BigDecimal,
    pub total_price: BigDecimal,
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
        let item = GoodsReceiptItem::new(
            cmd.goods_receipt_id,
            cmd.product_id,
            cmd.quantity,
            cmd.unit_price,
            cmd.total_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo
            .ensure_within_order(cmd.goods_receipt_id, cmd.product_id, cmd.quantity)
            .await?;

        self.repo.create(&item).await?;

        Ok(item)
    }
}
