//! Command untuk membuat daftar harga.

use shared::error::AppError;
use uuid::Uuid;

use crate::{domain::price_list::PriceList, ports::price_list_repository::PriceListRepository};

/// Niat membuat satu daftar harga baru.
pub struct CreatePriceListCommand {
    pub name: String,
    pub description: Option<String>,
    pub starts_at: Option<jiff::Timestamp>,
    pub ends_at: Option<jiff::Timestamp>,
}

/// Penanganan command.
pub struct CreatePriceListHandler<'a> {
    repo: &'a dyn PriceListRepository,
}

impl<'a> CreatePriceListHandler<'a> {
    pub fn new(repo: &'a dyn PriceListRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: CreatePriceListCommand) -> Result<Uuid, AppError> {
        let price_list = PriceList::new(cmd.name, cmd.description, cmd.starts_at, cmd.ends_at)
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.create(&price_list).await?;

        Ok(price_list.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePriceListRepository;

    #[tokio::test]
    async fn create_price_list_menyimpan_daftar_harga() {
        let repo = FakePriceListRepository::new();
        let handler = CreatePriceListHandler::new(&repo);

        let id = handler
            .handle(CreatePriceListCommand {
                name: "  Harga Grosir  ".into(),
                description: Some("deskripsi".into()),
                starts_at: None,
                ends_at: None,
            })
            .await
            .expect("pembuatan harus sukses");

        assert_eq!(repo.len(), 1);
        let price_list = repo.find_by_id(id).await.expect("query harus sukses");
        assert_eq!(
            price_list.map(|item| item.name),
            Some("Harga Grosir".into())
        );
    }

    #[tokio::test]
    async fn create_price_list_menolak_nama_kosong() {
        let repo = FakePriceListRepository::new();
        let handler = CreatePriceListHandler::new(&repo);

        let err = handler
            .handle(CreatePriceListCommand {
                name: "   ".into(),
                description: None,
                starts_at: None,
                ends_at: None,
            })
            .await
            .expect_err("nama kosong harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(repo.len(), 0);
    }
}
