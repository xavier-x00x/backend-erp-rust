use crate::domain::production_batch::ProductionBatch;
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ProductionBatchRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError>;
    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError>;
    /// Baca di dalam transaksi pemanggil dan kunci barisnya.
    async fn find_by_id_for_update(
        &self,
        uow: &mut UnitOfWork<'_>,
        id: Uuid,
    ) -> Result<Option<ProductionBatch>, AppError>;
    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError>;
    async fn list_components(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
    ) -> Result<Vec<(Uuid, BigDecimal, BigDecimal)>, AppError>;
}
