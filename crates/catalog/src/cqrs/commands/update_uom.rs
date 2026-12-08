//! Command untuk memperbarui satuan.

use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::uom::Uom,
    ports::uom_repository::UomRepository,
};

/// Niat memperbarui satuan.
pub struct UpdateUomCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub abbreviation: Option<String>,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdateUomHandler<'a> {
    repo: &'a dyn UomRepository,
}

impl<'a> UpdateUomHandler<'a> {
    pub fn new(repo: &'a dyn UomRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdateUomCommand) -> Result<Uom, AppError> {
        let mut uom = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("satuan tidak ditemukan"))?;

        if uom.code != cmd.code.trim()
            && let Some(existing) = self.repo.find_by_code(&cmd.code).await?
            && existing.id != cmd.id
        {
            return Err(AppError::conflict("kode satuan sudah dipakai"));
        }

        uom.update(cmd.code, cmd.name, cmd.abbreviation, cmd.is_active)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&uom).await?;

        Ok(uom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakeUomRepository;

    #[tokio::test]
    async fn update_uom_memperbarui_data() {
        let repo = FakeUomRepository::new();
        let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
        repo.create(&uom).await.expect("seed harus sukses");

        let hasil = UpdateUomHandler::new(&repo)
            .handle(UpdateUomCommand {
                id: uom.id,
                code: "  KG  ".into(),
                name: "  Kilogram  ".into(),
                abbreviation: Some("kg".into()),
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.code, "KG");
        assert_eq!(hasil.name, "Kilogram");
        assert_eq!(hasil.abbreviation.as_deref(), Some("kg"));
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_uom_menolak_kode_duplikat() {
        let repo = FakeUomRepository::new();
        let pertama = Uom::new("PCS", "Pieces", None).expect("data valid");
        let kedua = Uom::new("KG", "Kilogram", None).expect("data valid");
        repo.create(&pertama).await.expect("seed harus sukses");
        repo.create(&kedua).await.expect("seed harus sukses");

        let err = UpdateUomHandler::new(&repo)
            .handle(UpdateUomCommand {
                id: kedua.id,
                code: "PCS".into(),
                name: "Kilogram".into(),
                abbreviation: None,
                is_active: true,
            })
            .await
            .expect_err("kode duplikat harus ditolak");

        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn update_uom_mengembalikan_not_found() {
        let repo = FakeUomRepository::new();

        let err = UpdateUomHandler::new(&repo)
            .handle(UpdateUomCommand {
                id: Uuid::now_v7(),
                code: "PCS".into(),
                name: "Pieces".into(),
                abbreviation: None,
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
