use crate::domain::stock_opname::StockOpname;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockOpnameRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockOpname>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<StockOpname>, AppError>;
    async fn create(&self, item: &StockOpname) -> Result<(), AppError>;
    /// Baca di dalam transaksi pemanggil dan kunci barisnya.
    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<StockOpname>, AppError>;
    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &StockOpname,
    ) -> Result<(), AppError>;
}
