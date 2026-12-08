//! Kontrak penyimpanan konversi satuan produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::domain::product_uom_conversion::ProductUomConversion;

/// Operasi persistence yang dibutuhkan modul catalog untuk konversi satuan.
#[async_trait::async_trait]
pub trait ProductUomConversionRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductUomConversion>, AppError>;

    async fn list(
        &self,
        product_id: Option<Uuid>,
        uom_id: Option<Uuid>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ProductUomConversion>, AppError>;

    async fn count(&self, product_id: Option<Uuid>, uom_id: Option<Uuid>) -> Result<u64, AppError>;

    async fn create(&self, conversion: &ProductUomConversion) -> Result<(), AppError>;

    async fn update(&self, conversion: &ProductUomConversion) -> Result<(), AppError>;

    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
