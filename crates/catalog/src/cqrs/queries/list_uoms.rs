//! Query untuk daftar satuan berhalaman.

use shared::error::AppError;

use crate::{domain::uom::Uom, ports::uom_repository::UomRepository};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar satuan.
pub struct ListUomsQuery {
    pub page: u32,
    pub limit: u32,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListUomsResult {
    pub items: Vec<Uom>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar satuan.
pub struct ListUomsHandler<'a> {
    repo: &'a dyn UomRepository,
}

impl<'a> ListUomsHandler<'a> {
    pub fn new(repo: &'a dyn UomRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListUomsQuery) -> Result<ListUomsResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self.repo.list(limit, offset).await?;
        let total = self.repo.count().await?;

        Ok(ListUomsResult {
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
    use crate::ports::testing::FakeUomRepository;

    async fn seed(repo: &FakeUomRepository, jumlah: usize) {
        for i in 0..jumlah {
            let uom =
                Uom::new(format!("U{i:02}"), format!("Unit {i:02}"), None).expect("data valid");
            repo.create(&uom).await.expect("seed harus sukses");
        }
    }

    #[tokio::test]
    async fn list_uoms_menghitung_meta_dari_total_baris() {
        let repo = FakeUomRepository::new();
        seed(&repo, 25).await;

        let hasil = ListUomsHandler::new(&repo)
            .handle(ListUomsQuery { page: 2, limit: 10 })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 10);
        assert_eq!(hasil.total, 25);
        assert_eq!(hasil.page, 2);
    }

    #[tokio::test]
    async fn list_uoms_membatasi_limit_dan_page() {
        let repo = FakeUomRepository::new();
        seed(&repo, 3).await;

        let hasil = ListUomsHandler::new(&repo)
            .handle(ListUomsQuery {
                page: 0,
                limit: 500,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
