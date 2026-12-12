use crate::{
    domain::stock_adjustment::StockAdjustment,
    ports::{
        stock_adjustment_repository::StockAdjustmentRepository, stock_repository::StockRepository,
    },
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CreateStockAdjustmentCommand {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub adjusted_by: Option<Uuid>,
    pub notes: Option<String>,
}

pub struct CreateStockAdjustmentHandler<'a> {
    adjustment_repo: &'a dyn StockAdjustmentRepository,
    stock_repo: &'a dyn StockRepository,
}

impl<'a> CreateStockAdjustmentHandler<'a> {
    pub fn new(
        adjustment_repo: &'a dyn StockAdjustmentRepository,
        stock_repo: &'a dyn StockRepository,
    ) -> Self {
        Self {
            adjustment_repo,
            stock_repo,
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
            cmd.quantity,
            cmd.reason,
            cmd.reference_number,
            cmd.adjusted_by,
            cmd.notes,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;

        self.adjustment_repo.create(uow, &item).await?;

        if cmd.quantity > 0 {
            self.stock_repo
                .add_stock(uow, cmd.product_id, cmd.quantity)
                .await?;
        } else if cmd.quantity < 0 {
            self.stock_repo
                .reduce_stock(uow, cmd.product_id, -cmd.quantity)
                .await?;
        }

        Ok(item)
    }
}
