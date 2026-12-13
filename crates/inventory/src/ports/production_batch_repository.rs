use crate::domain::production_batch::{ProductionBatch, ProductionBatchOutput};
use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

#[async_trait::async_trait]
pub trait ProductionBatchRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductionBatch>, AppError>;
    async fn list(&self, limit: u32, offset: u32) -> Result<Vec<ProductionBatch>, AppError>;
    async fn create(&self, item: &ProductionBatch) -> Result<(), AppError>;
    /// Simpan batch beserta output di dalam transaksi pemanggil.
    async fn create_in_uow(
        &self,
        uow: &mut UnitOfWork<'_>,
        item: &ProductionBatch,
    ) -> Result<(), AppError>;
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
    /// Semua output batch di dalam transaksi pemanggil.
    async fn list_outputs(
        &self,
        uow: &mut UnitOfWork<'_>,
        batch_id: Uuid,
    ) -> Result<Vec<ProductionBatchOutput>, AppError>;
    /// Simpan kuantitas nyata satu output batch.
    async fn set_output_actual_qty(
        &self,
        uow: &mut UnitOfWork<'_>,
        output_id: Uuid,
        actual_qty: BigDecimal,
    ) -> Result<(), AppError>;
    async fn list_components(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
    ) -> Result<Vec<(Uuid, BigDecimal, BigDecimal)>, AppError>;
}
