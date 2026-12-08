//! Command untuk membuat pajak.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::tax::Tax, ports::tax_repository::TaxRepository};

/// Niat membuat satu pajak baru.
pub struct CreateTaxCommand {
    pub code: String,
    pub name: String,
    pub rate: BigDecimal,
}

/// Penanganan command; menerima trait agar bisa diuji tanpa DB.
pub struct CreateTaxHandler<'a> {
    repo: &'a dyn TaxRepository,
}

impl<'a> CreateTaxHandler<'a> {
    pub fn new(repo: &'a dyn TaxRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID pajak baru.
    pub async fn handle(&self, cmd: CreateTaxCommand) -> Result<Uuid, AppError> {
        let tax = Tax::new(cmd.code, cmd.name, cmd.rate)
            .map_err(|err| AppError::validation(err.to_string()))?;

        if self.repo.find_by_code(&tax.code).await?.is_some() {
            return Err(AppError::conflict("kode pajak sudah dipakai"));
        }

        self.repo.create(&tax).await?;

        Ok(tax.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeTaxRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn create_tax_menyimpan_pajak_baru() {
        let repo = FakeTaxRepository::new();
        let handler = CreateTaxHandler::new(&repo);

        let id = handler
            .handle(CreateTaxCommand {
                code: "  PPN  ".into(),
                name: "  Pajak Pertambahan Nilai  ".into(),
                rate: BigDecimal::from_str("11.00").expect("desimal valid"),
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let tax = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(tax.map(|item| item.code), Some("PPN".into()));
    }

    #[tokio::test]
    async fn create_tax_menolak_kode_kosong() {
        let repo = FakeTaxRepository::new();
        let handler = CreateTaxHandler::new(&repo);

        let err = handler
            .handle(CreateTaxCommand {
                code: "   ".into(),
                name: "PPN".into(),
                rate: BigDecimal::from(0),
            })
            .await
            .expect_err("kode kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_tax_menolak_kode_duplikat() {
        let repo = FakeTaxRepository::new();
        let handler = CreateTaxHandler::new(&repo);

        handler
            .handle(CreateTaxCommand {
                code: "PPN".into(),
                name: "Pajak 1".into(),
                rate: BigDecimal::from(10),
            })
            .await
            .expect("pembuatan pertama harus sukses");

        let err = handler
            .handle(CreateTaxCommand {
                code: "  ppn ".into(),
                name: "Pajak 2".into(),
                rate: BigDecimal::from(12),
            })
            .await
            .expect_err("kode sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }

    #[tokio::test]
    async fn create_tax_menolak_tarif_negatif() {
        let repo = FakeTaxRepository::new();
        let handler = CreateTaxHandler::new(&repo);

        let err = handler
            .handle(CreateTaxCommand {
                code: "PPN".into(),
                name: "PPN".into(),
                rate: BigDecimal::from(-1),
            })
            .await
            .expect_err("tarif negatif harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
