use bigdecimal::BigDecimal;
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Pembacaan harga produk milik modul catalog.
///
/// Hanya baca; perubahan stok tetap lewat command inventory. Sales tidak
/// menulis tabel catalog.
#[async_trait::async_trait]
pub trait ProductCatalogReader: Send + Sync {
    async fn find_price(
        &self,
        uow: &mut UnitOfWork<'_>,
        product_id: Uuid,
    ) -> Result<Option<BigDecimal>, AppError>;
}
