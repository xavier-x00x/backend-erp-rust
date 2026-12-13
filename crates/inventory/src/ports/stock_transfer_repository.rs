use crate::domain::report_filter::StockTransferListFilter;
use crate::domain::stock_transfer::StockTransfer;
use shared::error::AppError;
use shared::uow::UnitOfWork;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait StockTransferRepository: Send + Sync {
    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        transfer: &StockTransfer,
    ) -> Result<(), AppError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<StockTransfer>, AppError>;

    async fn list(&self) -> Result<Vec<StockTransfer>, AppError>;

    /// Daftar berhalaman dengan filter gudang, status, dan tanggal.
    async fn list_filtered(
        &self,
        filter: &StockTransferListFilter,
    ) -> Result<(Vec<StockTransfer>, u64), AppError>;

    async fn update(
        &self,
        uow: &mut UnitOfWork<'_>,
        transfer: &StockTransfer,
    ) -> Result<(), AppError>;
}
