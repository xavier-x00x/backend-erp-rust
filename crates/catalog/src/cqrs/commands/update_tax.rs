//! Command untuk memperbarui pajak.

use bigdecimal::BigDecimal;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::tax::Tax,
    ports::tax_repository::TaxRepository,
};

/// Niat memperbarui pajak.
pub struct UpdateTaxCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub rate: BigDecimal,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdateTaxHandler<'a> {
    repo: &'a dyn TaxRepository,
}

impl<'a> UpdateTaxHandler<'a> {
    pub fn new(repo: &'a dyn TaxRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateTaxCommand) -> Result<Tax, AppError> {
        let mut tax = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("pajak tidak ditemukan"))?;

        if tax.code != cmd.code.trim()
            && let Some(existing) = self.repo.find_by_code(&cmd.code).await?
            && existing.id != cmd.id
        {
            return Err(AppError::conflict("kode pajak sudah dipakai"));
        }

        tax.update(cmd.code, cmd.name, cmd.rate, cmd.is_active)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&tax).await?;

        Ok(tax)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeTaxRepository;
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    #[tokio::test]
    async fn update_tax_memperbarui_data() {
        let repo = FakeTaxRepository::new();
        let tax = Tax::new(
            "PPN",
            "Pajak Pertambahan Nilai",
            BigDecimal::from_str("11.00").expect("desimal valid"),
        )
        .expect("data valid");
        repo.create(&tax).await.expect("seed harus sukses");

        let hasil = UpdateTaxHandler::new(&repo)
            .handle(UpdateTaxCommand {
                id: tax.id,
                code: "  PPH  ".into(),
                name: "  Pajak Penghasilan  ".into(),
                rate: BigDecimal::from_str("5.00").expect("desimal valid"),
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.code, "PPH");
        assert_eq!(hasil.name, "Pajak Penghasilan");
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_tax_menolak_kode_duplikat() {
        let repo = FakeTaxRepository::new();
        let pertama = Tax::new("PPN", "PPN", BigDecimal::from(0)).expect("data valid");
        let kedua = Tax::new("PPH", "PPH", BigDecimal::from(0)).expect("data valid");
        repo.create(&pertama).await.expect("seed harus sukses");
        repo.create(&kedua).await.expect("seed harus sukses");

        let err = UpdateTaxHandler::new(&repo)
            .handle(UpdateTaxCommand {
                id: kedua.id,
                code: "PPN".into(),
                name: "PPH".into(),
                rate: BigDecimal::from(0),
                is_active: true,
            })
            .await
            .expect_err("kode duplikat harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_tax_mengembalikan_not_found() {
        let repo = FakeTaxRepository::new();

        let err = UpdateTaxHandler::new(&repo)
            .handle(UpdateTaxCommand {
                id: Uuid::now_v7(),
                code: "PPN".into(),
                name: "PPN".into(),
                rate: BigDecimal::from(0),
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
