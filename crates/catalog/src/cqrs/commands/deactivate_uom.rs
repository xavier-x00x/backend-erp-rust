//! Command untuk menonaktifkan satuan (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::uom_repository::UomRepository;

/// Niat menonaktifkan satuan tanpa menghapus barisnya.
pub struct DeactivateUomCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan satuan.
pub struct DeactivateUomHandler<'a> {
    repo: &'a dyn UomRepository,
}

impl<'a> DeactivateUomHandler<'a> {
    pub fn new(repo: &'a dyn UomRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivateUomCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::uom::Uom, ports::testing::FakeUomRepository};

    #[tokio::test]
    async fn deactivate_uom_mengubah_status_aktif() {
        let repo = FakeUomRepository::new();
        let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
        repo.create(&uom).await.expect("seed harus sukses");

        DeactivateUomHandler::new(&repo)
            .handle(DeactivateUomCommand { id: uom.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(uom.id)
            .await
            .expect("query harus sukses")
            .expect("satuan harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_uom_mengembalikan_not_found() {
        let repo = FakeUomRepository::new();

        let err = DeactivateUomHandler::new(&repo)
            .handle(DeactivateUomCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
