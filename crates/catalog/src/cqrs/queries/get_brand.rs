//! Query untuk mengambil satu brand.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::brand::Brand, ports::brand_repository::BrandRepository};

/// Niat membaca satu brand berdasarkan ID.
pub struct GetBrandQuery {
    pub id: Uuid,
}

/// Penanganan query detail brand.
pub struct GetBrandHandler<'a> {
    repo: &'a dyn BrandRepository,
}

impl<'a> GetBrandHandler<'a> {
    pub fn new(repo: &'a dyn BrandRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `404` (bukan `None`) karena handler HTTP tidak perlu
    /// memutuskan status code untuk kasus yang sudah jelas.
    pub async fn handle(&self, query: GetBrandQuery) -> Result<Brand, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("brand tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::brand::Brand, ports::testing::FakeBrandRepository};

    #[tokio::test]
    async fn get_brand_mengembalikan_brand_yang_ada() {
        let repo = FakeBrandRepository::new();
        let brand = Brand::new("Kopi", Some("biji kopi".into())).expect("nama valid");
        repo.create(&brand).await.expect("seed harus sukses");

        let hasil = GetBrandHandler::new(&repo)
            .handle(GetBrandQuery { id: brand.id })
            .await
            .expect("brand harus ditemukan");

        assert_eq!(hasil.name, "Kopi");
    }

    #[tokio::test]
    async fn get_brand_mengembalikan_not_found() {
        let repo = FakeBrandRepository::new();

        let err = GetBrandHandler::new(&repo)
            .handle(GetBrandQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
