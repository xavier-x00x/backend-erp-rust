//! Kontrak penyimpanan harga produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::product_price::ProductPrice;

/// Operasi persistence yang dibutuhkan modul catalog untuk harga produk.
#[async_trait::async_trait]
pub trait ProductPriceRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductPrice>, AppError>;

    async fn list(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductPrice>, AppError>;

    async fn count(
        &self,
        price_list_id: Option<Uuid>,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
    ) -> Result<u64, AppError>;

    async fn create(&self, price: &ProductPrice) -> Result<(), AppError>;

    async fn update(&self, price: &ProductPrice) -> Result<(), AppError>;

    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
