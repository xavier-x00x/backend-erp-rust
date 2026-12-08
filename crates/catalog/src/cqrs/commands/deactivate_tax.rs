//! Command untuk menonaktifkan pajak (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::tax_repository::TaxRepository;

/// Niat menonaktifkan pajak tanpa menghapus barisnya.
pub struct DeactivateTaxCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan pajak.
pub struct DeactivateTaxHandler<'a> {
    repo: &'a dyn TaxRepository,
}

impl<'a> DeactivateTaxHandler<'a> {
    pub fn new(repo: &'a dyn TaxRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivateTaxCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::tax::Tax, ports::testing::FakeTaxRepository};
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn deactivate_tax_mengubah_status_aktif() {
        let repo = FakeTaxRepository::new();
        let tax = Tax::new("PPN", "Pajak", BigDecimal::from(10)).expect("data valid");
        repo.create(&tax).await.expect("seed harus sukses");

        DeactivateTaxHandler::new(&repo)
            .handle(DeactivateTaxCommand { id: tax.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(tax.id)
            .await
            .expect("query harus sukses")
            .expect("pajak harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_tax_mengembalikan_not_found() {
        let repo = FakeTaxRepository::new();

        let err = DeactivateTaxHandler::new(&repo)
            .handle(DeactivateTaxCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
