use crate::{
    domain::stock_adjustment::StockAdjustment,
    ports::{
        inventory_stock_repository::InventoryStockRepository,
        stock_adjustment_repository::StockAdjustmentRepository,
    },
};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CreateStockAdjustmentCommand {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: BigDecimal,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<Uuid>,
    pub notes: Option<String>,
}

pub struct CreateStockAdjustmentHandler<'a> {
    adjustment_repo: &'a dyn StockAdjustmentRepository,
    inventory_repo: &'a dyn InventoryStockRepository,
}

impl<'a> CreateStockAdjustmentHandler<'a> {
    pub fn new(
        adjustment_repo: &'a dyn StockAdjustmentRepository,
        inventory_repo: &'a dyn InventoryStockRepository,
    ) -> Self {
        Self {
            adjustment_repo,
            inventory_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateStockAdjustmentCommand,
    ) -> Result<StockAdjustment, AppError> {
        let item = StockAdjustment::new(
            cmd.warehouse_id,
            cmd.product_id,
            cmd.quantity.clone(),
            cmd.reason,
            cmd.reference_number,
            cmd.adjusted_by,
            cmd.notes,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;

        self.adjustment_repo.create(uow, &item).await?;

        if cmd.quantity > 0 {
            self.inventory_repo
                .update_stock(
                    uow,
                    cmd.warehouse_id,
                    cmd.product_id,
                    cmd.quantity.clone(),
                    BigDecimal::from(0),
                )
                .await?;
        } else if cmd.quantity < 0 {
            self.inventory_repo
                .deduct_stock(uow, cmd.warehouse_id, cmd.product_id, -cmd.quantity.clone())
                .await?;
        }

        Ok(item)
    }
}
