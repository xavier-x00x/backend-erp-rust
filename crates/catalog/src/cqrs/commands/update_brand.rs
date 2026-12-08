//! Command untuk memperbarui brand.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::brand::Brand, ports::brand_repository::BrandRepository};

/// Niat memperbarui brand.
pub struct UpdateBrandCommand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdateBrandHandler<'a> {
    repo: &'a dyn BrandRepository,
}

impl<'a> UpdateBrandHandler<'a> {
    pub fn new(repo: &'a dyn BrandRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateBrandCommand) -> Result<Brand, AppError> {
        let mut brand = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("brand tidak ditemukan"))?;

        if brand.name != cmd.name.trim()
            && let Some(existing) = self.repo.find_by_name(&cmd.name).await?
            && existing.id != cmd.id
        {
            return Err(AppError::conflict("nama brand sudah dipakai"));
        }

        brand
            .update(cmd.name, cmd.description, cmd.is_active)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&brand).await?;

        Ok(brand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeBrandRepository;

    #[tokio::test]
    async fn update_brand_memperbarui_data() {
        let repo = FakeBrandRepository::new();
        let brand = Brand::new("Lama", None).expect("data valid");
        repo.create(&brand).await.expect("seed harus sukses");

        let hasil = UpdateBrandHandler::new(&repo)
            .handle(UpdateBrandCommand {
                id: brand.id,
                name: "  Baru  ".into(),
                description: Some("deskripsi".into()),
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.name, "Baru");
        assert_eq!(hasil.description.as_deref(), Some("deskripsi"));
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_brand_menolak_nama_duplikat() {
        let repo = FakeBrandRepository::new();
        let pertama = Brand::new("Pertama", None).expect("data valid");
        let kedua = Brand::new("Kedua", None).expect("data valid");
        repo.create(&pertama).await.expect("seed harus sukses");
        repo.create(&kedua).await.expect("seed harus sukses");

        let err = UpdateBrandHandler::new(&repo)
            .handle(UpdateBrandCommand {
                id: kedua.id,
                name: "Pertama".into(),
                description: None,
                is_active: true,
            })
            .await
            .expect_err("nama duplikat harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_brand_mengembalikan_not_found() {
        let repo = FakeBrandRepository::new();

        let err = UpdateBrandHandler::new(&repo)
            .handle(UpdateBrandCommand {
                id: Uuid::now_v7(),
                name: "Baru".into(),
                description: None,
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
