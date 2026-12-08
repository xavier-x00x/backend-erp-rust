//! Query untuk daftar konversi satuan produk berhalaman.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_uom_conversion::ProductUomConversion,
    ports::product_uom_conversion_repository::ProductUomConversionRepository,
};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar konversi satuan produk.
pub struct ListProductUomConversionsQuery {
    pub page: u32,
    pub limit: u32,
    pub product_id: Option<Uuid>,
    pub uom_id: Option<Uuid>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListProductUomConversionsResult {
    pub items: Vec<ProductUomConversion>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar konversi satuan produk.
pub struct ListProductUomConversionsHandler<'a> {
    repo: &'a dyn ProductUomConversionRepository,
}

impl<'a> ListProductUomConversionsHandler<'a> {
    pub fn new(repo: &'a dyn ProductUomConversionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListProductUomConversionsQuery,
    ) -> Result<ListProductUomConversionsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self
            .repo
            .list(query.product_id, query.uom_id, limit, offset)
            .await?;
        let total = self.repo.count(query.product_id, query.uom_id).await?;

        Ok(ListProductUomConversionsResult {
            items,
            page,
            limit,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeProductUomConversionRepository;
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn list_conversions_menghitung_meta() {
        let repo = FakeProductUomConversionRepository::new();
        for _ in 0..3 {
            let conversion = ProductUomConversion::new(
                Uuid::now_v7(),
                Uuid::now_v7(),
                BigDecimal::from(1),
                None,
                BigDecimal::from(0),
                BigDecimal::from(0),
                BigDecimal::from(0),
                BigDecimal::from(0),
                false,
                0,
            )
            .expect("data valid");
            repo.create(&conversion).await.expect("seed harus sukses");
        }

        let hasil = ListProductUomConversionsHandler::new(&repo)
            .handle(ListProductUomConversionsQuery {
                page: 1,
                limit: 10,
                product_id: None,
                uom_id: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 3);
        assert_eq!(hasil.total, 3);
    }
}
