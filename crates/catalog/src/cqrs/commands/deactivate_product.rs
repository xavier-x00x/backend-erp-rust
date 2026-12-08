//! Command untuk menonaktifkan produk (`DELETE` pada API).

use shared::error::AppError;
use uuid::Uuid;

use crate::ports::product_repository::ProductRepository;

/// Niat menonaktifkan produk tanpa menghapus barisnya.
pub struct DeactivateProductCommand {
    pub id: Uuid,
}

/// Penanganan command nonaktifkan produk.
pub struct DeactivateProductHandler<'a> {
    repo: &'a dyn ProductRepository,
}

impl<'a> DeactivateProductHandler<'a> {
    pub fn new(repo: &'a dyn ProductRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: DeactivateProductCommand) -> Result<(), AppError> {
        self.repo.set_active(cmd.id, false).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::product::Product, ports::testing::FakeProductRepository};
    use bigdecimal::BigDecimal;

    #[tokio::test]
    async fn deactivate_product_mengubah_status_aktif() {
        let repo = FakeProductRepository::new();
        let product = Product::new(
            "SKU",
            "Produk",
            None,
            None,
            None,
            BigDecimal::from(10),
            None,
            0,
            true,
        )
        .expect("data valid");
        repo.create(&product).await.expect("seed harus sukses");

        DeactivateProductHandler::new(&repo)
            .handle(DeactivateProductCommand { id: product.id })
            .await
            .expect("nonaktifkan harus sukses");

        let tersimpan = repo
            .find_by_id(product.id)
            .await
            .expect("query harus sukses")
            .expect("produk harus ada");
        assert!(!tersimpan.is_active);
    }

    #[tokio::test]
    async fn deactivate_product_mengembalikan_not_found() {
        let repo = FakeProductRepository::new();

        let err = DeactivateProductHandler::new(&repo)
            .handle(DeactivateProductCommand { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus ditolak");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
