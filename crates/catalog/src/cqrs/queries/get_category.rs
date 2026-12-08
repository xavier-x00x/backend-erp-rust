//! Query untuk mengambil satu kategori.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::category::Category, ports::category_repository::CategoryRepository};

/// Niat membaca satu kategori berdasarkan ID.
pub struct GetCategoryQuery {
    pub id: Uuid,
}

/// Penanganan query detail kategori.
pub struct GetCategoryHandler<'a> {
    repo: &'a dyn CategoryRepository,
}

impl<'a> GetCategoryHandler<'a> {
    pub fn new(repo: &'a dyn CategoryRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan `404` (bukan `None`) karena handler HTTP tidak perlu
    /// memutuskan status code untuk kasus yang sudah jelas.
    pub async fn handle(&self, query: GetCategoryQuery) -> Result<Category, AppError> {
        self.repo
            .find_by_id(query.id)
            .await?
            .ok_or_else(|| AppError::not_found("kategori tidak ditemukan"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::category::Category, ports::testing::FakeCategoryRepository};

    #[tokio::test]
    async fn get_category_mengembalikan_kategori_yang_ada() {
        let repo = FakeCategoryRepository::new();
        let kategori = Category::new("Makanan", Some("makanan & minuman".into()), None, 0)
            .expect("nama valid");
        repo.create(&kategori).await.expect("seed harus sukses");

        let hasil = GetCategoryHandler::new(&repo)
            .handle(GetCategoryQuery { id: kategori.id })
            .await
            .expect("kategori harus ditemukan");

        assert_eq!(hasil.name, "Makanan");
    }

    #[tokio::test]
    async fn get_category_mengembalikan_not_found() {
        let repo = FakeCategoryRepository::new();

        let err = GetCategoryHandler::new(&repo)
            .handle(GetCategoryQuery { id: Uuid::now_v7() })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
