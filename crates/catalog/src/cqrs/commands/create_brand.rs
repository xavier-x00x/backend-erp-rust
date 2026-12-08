//! Command untuk membuat brand.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::brand::Brand, ports::brand_repository::BrandRepository};

/// Niat membuat satu brand baru.
pub struct CreateBrandCommand {
    pub name: String,
    pub description: Option<String>,
}

/// Penanganan command; menerima trait, bukan `MySqlPool`, agar bisa diuji tanpa DB.
pub struct CreateBrandHandler<'a> {
    repo: &'a dyn BrandRepository,
}

impl<'a> CreateBrandHandler<'a> {
    pub fn new(repo: &'a dyn BrandRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID brand baru.
    ///
    /// Response lengkap diambil presentation lewat query, sesuai `rules.md` 4.6.
    pub async fn handle(&self, cmd: CreateBrandCommand) -> Result<Uuid, AppError> {
        let brand = Brand::new(cmd.name, cmd.description)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&brand).await?;

        Ok(brand.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeBrandRepository;

    #[tokio::test]
    async fn create_brand_menyimpan_brand_baru() {
        let repo = FakeBrandRepository::new();
        let handler = CreateBrandHandler::new(&repo);

        let id = handler
            .handle(CreateBrandCommand {
                name: "  Kopi Nusantara ".into(),
                description: Some("biji kopi lokal".into()),
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let brand = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(brand.map(|brand| brand.name), Some("Kopi Nusantara".into()));
    }

    #[tokio::test]
    async fn create_brand_menolak_nama_kosong() {
        let repo = FakeBrandRepository::new();
        let handler = CreateBrandHandler::new(&repo);

        let err = handler
            .handle(CreateBrandCommand {
                name: "   ".into(),
                description: None,
            })
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
