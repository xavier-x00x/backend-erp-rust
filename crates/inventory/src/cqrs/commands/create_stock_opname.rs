use crate::domain::stock_opname::StockOpname;
use crate::ports::stock_opname_repository::StockOpnameRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct CreateStockOpnameCommand {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub physical_count: bigdecimal::BigDecimal,
    pub system_count: bigdecimal::BigDecimal,
    pub checked_by: Option<Uuid>,
    pub notes: Option<String>,
}
pub struct CreateStockOpnameHandler<'a> {
    repo: &'a dyn StockOpnameRepository,
}
impl<'a> CreateStockOpnameHandler<'a> {
    pub fn new(repo: &'a dyn StockOpnameRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, cmd: CreateStockOpnameCommand) -> Result<StockOpname, AppError> {
        let item = StockOpname::new(
            cmd.warehouse_id,
            cmd.product_id,
            cmd.physical_count,
            cmd.system_count,
            cmd.checked_by,
            cmd.notes,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;
        self.repo.create(&item).await?;
        Ok(item)
    }
}
