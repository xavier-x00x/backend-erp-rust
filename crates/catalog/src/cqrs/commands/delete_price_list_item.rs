//! Command untuk menghapus item harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::price_list_item_repository::PriceListItemRepository;

/// Niat menghapus item harga.
pub struct DeletePriceListItemCommand {
    pub id: Uuid,
}

/// Penanganan command.
pub struct DeletePriceListItemHandler<'a> {
    repo: &'a dyn PriceListItemRepository,
}

impl<'a> DeletePriceListItemHandler<'a> {
    pub fn new(repo: &'a dyn PriceListItemRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeletePriceListItemCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::price_list_item::PriceListItem, ports::testing::FakePriceListItemRepository,
    };
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn delete_price_list_item_menghapus_item() {
        let repo = FakePriceListItemRepository::new();
        let item = PriceListItem::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(10),
            None,
            None,
        )
        .expect("data valid");
        repo.create(&item).await.expect("seed harus sukses");

        DeletePriceListItemHandler::new(&repo)
            .handle(DeletePriceListItemCommand { id: item.id })
            .await
            .expect("hapus harus sukses");

        assert!(
            repo.find_by_id(item.id)
                .await
                .expect("query harus sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_price_list_item_mengembalikan_not_found() {
        let repo = FakePriceListItemRepository::new();

        let err = DeletePriceListItemHandler::new(&repo)
            .handle(DeletePriceListItemCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
