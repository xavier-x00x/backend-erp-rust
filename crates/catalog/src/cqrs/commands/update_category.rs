//! Command untuk memperbarui kategori.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::category::Category, ports::category_repository::CategoryRepository};

/// Niat memperbarui kategori.
pub struct UpdateCategoryCommand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdateCategoryHandler<'a> {
    repo: &'a dyn CategoryRepository,
}

impl<'a> UpdateCategoryHandler<'a> {
    pub fn new(repo: &'a dyn CategoryRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateCategoryCommand) -> Result<Category, AppError> {
        let mut category = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("kategori tidak ditemukan"))?;

        // Cegah siklus pada parent: telusuri rantai induk sampai akar.
        if let Some(mut parent_id) = cmd.parent_id {
            let mut visited = std::collections::HashSet::new();
            while visited.insert(parent_id) {
                if parent_id == cmd.id {
                    return Err(AppError::validation(
                        "kategori induk membentuk siklus",
                    ));
                }
                match self.repo.find_by_id(parent_id).await? {
                    Some(parent) => match parent.parent_id {
                        Some(next) => parent_id = next,
                        None => break,
                    },
                    None => break,
                }
            }
        }

        category
            .update(
                cmd.name,
                cmd.description,
                cmd.parent_id,
                cmd.sort_order,
                cmd.is_active,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&category).await?;

        Ok(category)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeCategoryRepository;

    #[tokio::test]
    async fn update_category_memperbarui_data() {
        let repo = FakeCategoryRepository::new();
        let category = Category::new("Lama", None, None, 1).expect("data valid");
        repo.create(&category).await.expect("seed harus sukses");

        let hasil = UpdateCategoryHandler::new(&repo)
            .handle(UpdateCategoryCommand {
                id: category.id,
                name: "  Baru  ".into(),
                description: Some("deskripsi".into()),
                parent_id: None,
                sort_order: 5,
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.name, "Baru");
        assert_eq!(hasil.sort_order, 5);
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_category_menolak_induk_diri_sendiri() {
        let repo = FakeCategoryRepository::new();
        let category = Category::new("Kategori", None, None, 0).expect("data valid");
        repo.create(&category).await.expect("seed harus sukses");

        let err = UpdateCategoryHandler::new(&repo)
            .handle(UpdateCategoryCommand {
                id: category.id,
                name: "Kategori".into(),
                description: None,
                parent_id: Some(category.id),
                sort_order: 0,
                is_active: true,
            })
            .await
            .expect_err("induk diri sendiri harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn update_category_mengembalikan_not_found() {
        let repo = FakeCategoryRepository::new();

        let err = UpdateCategoryHandler::new(&repo)
            .handle(UpdateCategoryCommand {
                id: Uuid::now_v7(),
                name: "Baru".into(),
                description: None,
                parent_id: None,
                sort_order: 0,
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
