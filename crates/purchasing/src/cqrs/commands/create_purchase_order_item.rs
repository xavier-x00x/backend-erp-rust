use crate::domain::purchase_order_item::PurchaseOrderItem;
use crate::ports::purchase_order_item_repository::PurchaseOrderItemRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreatePurchaseOrderItemCommand {
    pub purchase_order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub unit_price: BigDecimal,
    pub discount_percent: BigDecimal,
    pub tax_rate: BigDecimal,
    pub total_price: BigDecimal,
}

pub struct CreatePurchaseOrderItemHandler<'a> {
    repo: &'a dyn PurchaseOrderItemRepository,
}

impl<'a> CreatePurchaseOrderItemHandler<'a> {
    pub fn new(repo: &'a dyn PurchaseOrderItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        cmd: CreatePurchaseOrderItemCommand,
    ) -> Result<PurchaseOrderItem, AppError> {
        let item = PurchaseOrderItem::new(
            cmd.purchase_order_id,
            cmd.product_id,
            cmd.quantity,
            cmd.unit_price,
            cmd.discount_percent,
            cmd.tax_rate,
            cmd.total_price,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&item).await?;

        Ok(item)
    }
}
