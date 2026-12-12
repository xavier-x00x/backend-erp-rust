use crate::{
    domain::stock_disposal::StockDisposal,
    ports::{
        stock_disposal_repository::StockDisposalRepository, stock_repository::StockRepository,
    },
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

pub struct CreateStockDisposalCommand {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub reason: String,
    pub reference_number: Option<String>,
    pub disposed_by: Option<Uuid>,
    pub notes: Option<String>,
}

pub struct CreateStockDisposalHandler<'a> {
    disposal_repo: &'a dyn StockDisposalRepository,
    stock_repo: &'a dyn StockRepository,
}

impl<'a> CreateStockDisposalHandler<'a> {
    pub fn new(
        disposal_repo: &'a dyn StockDisposalRepository,
        stock_repo: &'a dyn StockRepository,
    ) -> Self {
        Self {
            disposal_repo,
            stock_repo,
        }
    }

    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreateStockDisposalCommand,
    ) -> Result<StockDisposal, AppError> {
        let item = StockDisposal::new(
            cmd.warehouse_id,
            cmd.product_id,
            cmd.quantity,
            cmd.reason,
            cmd.reference_number,
            cmd.disposed_by,
            cmd.notes,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;

        self.disposal_repo.create(uow, &item).await?;
        self.stock_repo
            .reduce_stock(uow, cmd.product_id, cmd.quantity)
            .await?;

        Ok(item)
    }
}
