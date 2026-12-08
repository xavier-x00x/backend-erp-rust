//! Command untuk menonaktifkan daftar harga (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::price_list_repository::PriceListRepository;

/// Niat menonaktifkan daftar harga tanpa menghapus barisnya.
pub struct DeactivatePriceListCommand {
    pub id: Uuid,
}

/// Penanganan command.
pub struct DeactivatePriceListHandler<'a> {
    repo: &'a dyn PriceListRepository,
}

impl<'a> DeactivatePriceListHandler<'a> {
    pub fn new(repo: &'a dyn PriceListRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivatePriceListCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::price_list::PriceList, ports::testing::FakePriceListRepository};

    #[tokio::test]
    async fn deactivate_price_list_mengubah_status_aktif() {
        let repo = FakePriceListRepository::new();
        let price_list = PriceList::new("Harga", None, None, None).expect("data valid");
        repo.create(&price_list).await.expect("seed harus sukses");

        DeactivatePriceListHandler::new(&repo)
            .handle(DeactivatePriceListCommand { id: price_list.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(price_list.id)
            .await
            .expect("query harus sukses")
            .expect("daftar harga harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_price_list_mengembalikan_not_found() {
        let repo = FakePriceListRepository::new();

        let err = DeactivatePriceListHandler::new(&repo)
            .handle(DeactivatePriceListCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
