use crate::domain::stock_disposal::StockDisposal;
use crate::ports::stock_disposal_repository::StockDisposalRepository;
use shared::error::AppError;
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
    repo: &'a dyn StockDisposalRepository,
}
impl<'a> CreateStockDisposalHandler<'a> {
    pub fn new(repo: &'a dyn StockDisposalRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateStockDisposalCommand) -> Result<StockDisposal, AppError> {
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
        self.repo.create(&item).await?;
        Ok(item)
    }
}
