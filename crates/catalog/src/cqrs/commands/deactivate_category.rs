//! Command untuk menonaktifkan kategori (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::category_repository::CategoryRepository;

/// Niat menonaktifkan kategori tanpa menghapus barisnya.
pub struct DeactivateCategoryCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan kategori.
pub struct DeactivateCategoryHandler<'a> {
    repo: &'a dyn CategoryRepository,
}

impl<'a> DeactivateCategoryHandler<'a> {
    pub fn new(repo: &'a dyn CategoryRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `()`; repository yang memutuskan 404 bila ID tidak ada.
    pub async fn handle(&self, cmd: DeactivateCategoryCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::category::Category, ports::testing::FakeCategoryRepository};

    #[tokio::test]
    async fn deactivate_category_mengubah_status_aktif() {
        let repo = FakeCategoryRepository::new();
        let kategori = Category::new("Makanan", None, None, 0).expect("nama valid");
        repo.create(&kategori).await.expect("seed harus sukses");

        DeactivateCategoryHandler::new(&repo)
            .handle(DeactivateCategoryCommand { id: kategori.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(kategori.id)
            .await
            .expect("query harus sukses")
            .expect("kategori harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_category_mengembalikan_not_found() {
        let repo = FakeCategoryRepository::new();

        let err = DeactivateCategoryHandler::new(&repo)
            .handle(DeactivateCategoryCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
