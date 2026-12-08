//! Query untuk mengambil satu pajak.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::tax::Tax, ports::tax_repository::TaxRepository};

/// Niat membaca satu pajak berdasarkan ID.
pub struct GetTaxQuery {
    pub id: Uuid,
}

/// Penanganan query detail pajak.
pub struct GetTaxHandler<'a> {
    repo: &'a dyn TaxRepository,
}

impl<'a> GetTaxHandler<'a> {
    pub fn new(repo: &'a dyn TaxRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, query: GetTaxQuery) -> Result<Tax, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("pajak tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::tax::Tax, ports::testing::FakeTaxRepository};
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn get_tax_mengembalikan_pajak_yang_ada() {
        let repo = FakeTaxRepository::new();
        let tax = Tax::new("PPN", "Pajak", BigDecimal::from(10)).expect("data valid");
        repo.create(&tax).await.expect("seed harus sukses");

        let hasil = GetTaxHandler::new(&repo)
            .handle(GetTaxQuery { id: tax.id })
            .await
            .expect("pajak harus ditemukan");

        assert_eq!(hasil.code, "PPN");
    }

    #[tokio::test]
    async fn get_tax_mengembalikan_not_found() {
        let repo = FakeTaxRepository::new();

        let err = GetTaxHandler::new(&repo)
            .handle(GetTaxQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
