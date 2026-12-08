//! Command untuk membuat kategori.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::category::Category, ports::category_repository::CategoryRepository};

/// Niat membuat satu kategori baru.
pub struct CreateCategoryCommand {
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
}

/// Penanganan command; menerima trait, bukan `MySqlPool`, agar bisa diuji tanpa DB.
pub struct CreateCategoryHandler<'a> {
    repo: &'a dyn CategoryRepository,
}

impl<'a> CreateCategoryHandler<'a> {
    pub fn new(repo: &'a dyn CategoryRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID kategori baru.
    pub async fn handle(&self, cmd: CreateCategoryCommand) -> Result<Uuid, AppError> {
        let category = Category::new(cmd.name, cmd.description, cmd.parent_id, cmd.sort_order)
            .map_err(|err| AppError::validation(err.to_string()))?;

        // Kategori tidak boleh menjadi induk bagi dirinya sendiri.
        if category.parent_id == Some(category.id) {
            return Err(AppError::validation(
                "kategori tidak boleh menjadi induk dirinya sendiri",
            ));
        }

        // Induk yang dirujuk harus ada.
        if let Some(parent_id) = category.parent_id
            && self.repo.find_by_id(parent_id).await?.is_none()
        {
            return Err(AppError::validation("kategori induk tidak ditemukan"));
        }

        self.repo.create(&category).await?;

        Ok(category.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeCategoryRepository;

    #[tokio::test]
    async fn create_category_menyimpan_kategori_baru() {
        let repo = FakeCategoryRepository::new();
        let handler = CreateCategoryHandler::new(&repo);

        let id = handler
            .handle(CreateCategoryCommand {
                name: "  Elektronik  ".into(),
                description: Some("perangkat elektronik".into()),
                parent_id: None,
                sort_order: 10,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let kategori = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(kategori.map(|item| item.name), Some("Elektronik".into()));
    }

    #[tokio::test]
    async fn create_category_menolak_nama_kosong() {
        let repo = FakeCategoryRepository::new();
        let handler = CreateCategoryHandler::new(&repo);

        let err = handler
            .handle(CreateCategoryCommand {
                name: "   ".into(),
                description: None,
                parent_id: None,
                sort_order: 0,
            })
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_category_menolak_induk_tidak_ada() {
        let repo = FakeCategoryRepository::new();
        let handler = CreateCategoryHandler::new(&repo);

        let err = handler
            .handle(CreateCategoryCommand {
                name: "Laptop".into(),
                description: None,
                parent_id: Some(Uuid::now_v7()),
                sort_order: 0,
            })
            .await
            .expect_err("induk tidak ada harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_category_menerima_induk_yang_ada() {
        let repo = FakeCategoryRepository::new();
        let induk = Category::new("Elektronik", None, None, 0).expect("nama valid");
        repo.create(&induk).await.expect("seed harus sukses");

        let handler = CreateCategoryHandler::new(&repo);
        let id = handler
            .handle(CreateCategoryCommand {
                name: "Laptop".into(),
                description: None,
                parent_id: Some(induk.id),
                sort_order: 0,
            })
            .await
            .expect("pembuatan harus sukses");

        let kategori = repo
            .find_by_id(id)
            .await
            .expect("query harus sukses")
            .expect("kategori ada");
        assert_eq!(kategori.parent_id, Some(induk.id));
    }
}
