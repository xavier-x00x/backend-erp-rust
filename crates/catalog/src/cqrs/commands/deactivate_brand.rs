//! Command untuk menonaktifkan brand (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::brand_repository::BrandRepository;

/// Niat menonaktifkan brand tanpa menghapus barisnya.
pub struct DeactivateBrandCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan brand.
pub struct DeactivateBrandHandler<'a> {
    repo: &'a dyn BrandRepository,
}

impl<'a> DeactivateBrandHandler<'a> {
    pub fn new(repo: &'a dyn BrandRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; repository yang memutuskan 404 bila ID tidak ada.
    pub async fn handle(&self, cmd: DeactivateBrandCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::brand::Brand, ports::testing::FakeBrandRepository};

    #[tokio::test]
    async fn deactivate_brand_mengubah_status_aktif() {
        let repo = FakeBrandRepository::new();
        let brand = Brand::new("Kopi", None).expect("nama valid");
        repo.create(&brand).await.expect("seed harus sukses");

        DeactivateBrandHandler::new(&repo)
            .handle(DeactivateBrandCommand { id: brand.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(brand.id)
            .await
            .expect("query harus sukses")
            .expect("brand harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_brand_mengembalikan_not_found() {
        let repo = FakeBrandRepository::new();

        let err = DeactivateBrandHandler::new(&repo)
            .handle(DeactivateBrandCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
