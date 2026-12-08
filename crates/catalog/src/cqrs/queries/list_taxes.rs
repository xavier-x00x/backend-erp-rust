//! Query untuk daftar pajak berhalaman.

use shared::error::AppError;

use crate::{domain::tax::Tax, ports::tax_repository::TaxRepository};

/// Batas default jumlah baris per halaman.
pub const DEFAULT_LIMIT: u32 = 20;

/// Batas maksimum jumlah baris per halaman.
pub const MAX_LIMIT: u32 = 100;

/// Niat membaca daftar pajak.
pub struct ListTaxesQuery {
    pub page: u32,
    pub limit: u32,
}

/// Hasil query yang sudah dinormalisasi.
pub struct ListTaxesResult {
    pub items: Vec<Tax>,
    pub page: u32,
    pub limit: u32,
    pub total: u64,
}

/// Penanganan query daftar pajak.
pub struct ListTaxesHandler<'a> {
    repo: &'a dyn TaxRepository,
}

impl<'a> ListTaxesHandler<'a> {
    pub fn new(repo: &'a dyn TaxRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: ListTaxesQuery) -> Result<ListTaxesResult, AppError> {
        let page = query.page.max(1);
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let offset = (page - 1).saturating_mul(limit);

        let items = self.repo.list(limit, offset).await?;
        let total = self.repo.count().await?;

        Ok(ListTaxesResult {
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
    use crate::ports::testing::FakeTaxRepository;

    async fn seed(repo: &FakeTaxRepository, jumlah: usize) {
        for i in 0..jumlah {
            let tax = Tax::new(
                format!("T{i:02}"),
                format!("Tax {i:02}"),
                bigdecimal::BigDecimal::from(i as i64),
            )
            .expect("data valid");
            repo.create(&tax).await.expect("seed harus sukses");
        }
    }

    #[tokio::test]
    async fn list_taxes_menghitung_meta_dari_total_baris() {
        let repo = FakeTaxRepository::new();
        seed(&repo, 25).await;

        let hasil = ListTaxesHandler::new(&repo)
            .handle(ListTaxesQuery { page: 2, limit: 10 })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.items.len(), 10);
        assert_eq!(hasil.total, 25);
        assert_eq!(hasil.page, 2);
    }

    #[tokio::test]
    async fn list_taxes_membatasi_limit_dan_page() {
        let repo = FakeTaxRepository::new();
        seed(&repo, 3).await;

        let hasil = ListTaxesHandler::new(&repo)
            .handle(ListTaxesQuery {
                page: 0,
                limit: 500,
            })
            .await
            .expect("query harus sukses");

        assert_eq!(hasil.page, 1);
        assert_eq!(hasil.limit, MAX_LIMIT);
    }
}
