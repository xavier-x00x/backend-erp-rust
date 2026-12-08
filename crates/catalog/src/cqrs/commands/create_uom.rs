//! Command untuk membuat satuan (UOM).

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::uom::Uom, ports::uom_repository::UomRepository};

/// Niat membuat satu satuan baru.
pub struct CreateUomCommand {
    pub code: String,
    pub name: String,
    pub abbreviation: Option<String>,
}

/// Penanganan command; menerima trait agar bisa diuji tanpa DB.
pub struct CreateUomHandler<'a> {
    repo: &'a dyn UomRepository,
}

impl<'a> CreateUomHandler<'a> {
    pub fn new(repo: &'a dyn UomRepository) -> Self {
        Self { repo }
    }

    /// Mengembalikan ID satuan baru.
    pub async fn handle(&self, cmd: CreateUomCommand) -> Result<Uuid, AppError> {
        let uom = Uom::new(cmd.code, cmd.name, cmd.abbreviation)
            .map_err(|err| AppError::validation(err.to_string()))?;

        if self.repo.find_by_code(&uom.code).await?.is_some() {
            return Err(AppError::conflict("kode satuan sudah dipakai"));
        }

        self.repo.create(&uom).await?;

        Ok(uom.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeUomRepository;

    #[tokio::test]
    async fn create_uom_menyimpan_satuan_baru() {
        let repo = FakeUomRepository::new();
        let handler = CreateUomHandler::new(&repo);

        let id = handler
            .handle(CreateUomCommand {
                code: "  pcs  ".into(),
                name: "  Pieces  ".into(),
                abbreviation: Some("pcs".into()),
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let uom = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(uom.map(|item| item.code), Some("pcs".into()));
    }

    #[tokio::test]
    async fn create_uom_menolak_kode_kosong() {
        let repo = FakeUomRepository::new();
        let handler = CreateUomHandler::new(&repo);

        let err = handler
            .handle(CreateUomCommand {
                code: "   ".into(),
                name: "Pieces".into(),
                abbreviation: None,
            })
            .await
            .expect_err("kode kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }

    #[tokio::test]
    async fn create_uom_menolak_kode_duplikat() {
        let repo = FakeUomRepository::new();
        let handler = CreateUomHandler::new(&repo);

        handler
            .handle(CreateUomCommand {
                code: "PCS".into(),
                name: "Pieces".into(),
                abbreviation: None,
            })
            .await
            .expect("pembuatan pertama harus sukses");

        let err = handler
            .handle(CreateUomCommand {
                code: "  pcs ".into(),
                name: "Pieces 2".into(),
                abbreviation: None,
            })
            .await
            .expect_err("kode sama harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
        assert_eq!(repo.len(), 1);
    }
}
