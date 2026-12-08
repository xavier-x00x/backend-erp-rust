//! Command untuk menghapus harga produk.

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::product_price_repository::ProductPriceRepository;

/// Niat menghapus harga produk.
pub struct DeleteProductPriceCommand {
    pub id: Uuid,
}

/// Penanganan command.
pub struct DeleteProductPriceHandler<'a> {
    repo: &'a dyn ProductPriceRepository,
}

impl<'a> DeleteProductPriceHandler<'a> {
    pub fn new(repo: &'a dyn ProductPriceRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeleteProductPriceCommand) -> Result<(), AppError> {
        self.repo.delete(cmd.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::product_price::ProductPrice, ports::testing::FakeProductPriceRepository};
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn delete_product_price_menghapus_harga() {
        let repo = FakeProductPriceRepository::new();
        let price = ProductPrice::new(
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            BigDecimal::from(0),
            BigDecimal::from(10),
        )
        .expect("data valid");
        repo.create(&price).await.expect("seed harus sukses");

        DeleteProductPriceHandler::new(&repo)
            .handle(DeleteProductPriceCommand { id: price.id })
            .await
            .expect("hapus harus sukses");

        assert!(
            repo.find_by_id(price.id)
                .await
                .expect("query harus sukses")
                .is_none()
        );
    }

    #[tokio::test]
    async fn delete_product_price_mengembalikan_not_found() {
        let repo = FakeProductPriceRepository::new();

        let err = DeleteProductPriceHandler::new(&repo)
            .handle(DeleteProductPriceCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
