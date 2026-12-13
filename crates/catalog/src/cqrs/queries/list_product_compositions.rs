//! Query untuk daftar komposisi produk (BOM) berhalaman.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::product_composition::ProductComposition,
    ports::product_composition_repository::ProductCompositionRepository,
};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar komposisi produk.
pub struct ListProductCompositionsQuery {
    pub page: u32,
    pub limit: u32,
    pub product_id: Option<Uuid>,
    pub component_product_id: Option<Uuid>,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListProductCompositionsResult {
    pub items: Vec<ProductComposition>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar komposisi produk.
pub struct ListProductCompositionsHandler<'a> {
    repo: &'a dyn ProductCompositionRepository,
}

impl<'a> ListProductCompositionsHandler<'a> {
    pub fn new(repo: &'a dyn ProductCompositionRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(
        &self,
        query: ListProductCompositionsQuery,
    ) -> Result<ListProductCompositionsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self
            .repo
            .list(query.product_id, query.component_product_id, limit, offset)
            .await?;
        let total = self
            .repo
            .count(query.product_id, query.component_product_id)
            .await?;

        Ok(ListProductCompositionsResult {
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
    use crate::ports::testing::FakeProductCompositionRepository;

    #[tokio::test]
    async fn list_product_compositions_menghitung_meta() {
        let repo = FakeProductCompositionRepository::new();
        for _ in 0..3 {
            let composition = ProductComposition::new(
                Uuid::now_v7(),
                Uuid::now_v7(),
                bigdecimal::BigDecimal::from(1),
                bigdecimal::BigDecimal::from(0),
                Uuid::now_v7(),
                None,
            )
            .expect("data valid");
            repo.create(&composition).await.expect("seed harus sukses");
        }

        let hasil = ListProductCompositionsHandler::new(&repo)
            .handle(ListProductCompositionsQuery {
                page: 1,
                limit: 10,
                product_id: None,
                component_product_id: None,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 3);
        assert_eq!(hasil.total, 3);
    }
}
