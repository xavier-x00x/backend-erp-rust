//! Command untuk memperbarui daftar harga.

use jiff::Timestamp;
use shared::error::AppError;
use uuid::Uuid;

use crate::{
    domain::price_list::PriceList,
    ports::price_list_repository::PriceListRepository,
};

/// Niat memperbarui daftar harga.
pub struct UpdatePriceListCommand {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub is_active: bool,
}

/// Penanganan command.
pub struct UpdatePriceListHandler<'a> {
    repo: &'a dyn PriceListRepository,
}

impl<'a> UpdatePriceListHandler<'a> {
    pub fn new(repo: &'a dyn PriceListRepository) -> Self {
        Self { repo }
    }

    pub async fn handle(&self, cmd: UpdatePriceListCommand) -> Result<PriceList, AppError> {
        let mut price_list = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("daftar harga tidak ditemukan"))?;

        price_list
            .update(
                cmd.name,
                cmd.description,
                cmd.starts_at,
                cmd.ends_at,
                cmd.is_active,
            )
            .map_err(|err| AppError::validation(err.to_string()))?;

        self.repo.update(&price_list).await?;

        Ok(price_list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePriceListRepository;
    use std::str::FromStr;

    #[tokio::test]
    async fn update_price_list_memperbarui_data() {
        let repo = FakePriceListRepository::new();
        let price_list = PriceList::new("Lama", None, None, None).expect("data valid");
        repo.create(&price_list).await.expect("seed harus sukses");

        let hasil = UpdatePriceListHandler::new(&repo)
            .handle(UpdatePriceListCommand {
                id: price_list.id,
                name: "  Baru  ".into(),
                description: Some("deskripsi".into()),
                starts_at: None,
                ends_at: None,
                is_active: false,
            })
            .await
            .expect("update harus sukses");

        assert_eq!(hasil.name, "Baru");
        assert_eq!(hasil.description.as_deref(), Some("deskripsi"));
        assert!(!hasil.is_active);
    }

    #[tokio::test]
    async fn update_price_list_menolak_periode_terbalik() {
        let repo = FakePriceListRepository::new();
        let price_list = PriceList::new("Harga", None, None, None).expect("data valid");
        repo.create(&price_list).await.expect("seed harus sukses");

        let starts = jiff::Timestamp::from_str("2026-01-02T00:00:00Z").expect("timestamp valid");
        let ends = jiff::Timestamp::from_str("2026-01-01T00:00:00Z").expect("timestamp valid");

        let err = UpdatePriceListHandler::new(&repo)
            .handle(UpdatePriceListCommand {
                id: price_list.id,
                name: "Harga".into(),
                description: None,
                starts_at: Some(starts),
                ends_at: Some(ends),
                is_active: true,
            })
            .await
            .expect_err("periode terbalik harus ditolak");

        assert!(matches!(err, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn update_price_list_mengembalikan_not_found() {
        let repo = FakePriceListRepository::new();

        let err = UpdatePriceListHandler::new(&repo)
            .handle(UpdatePriceListCommand {
                id: Uuid::now_v7(),
                name: "Baru".into(),
                description: None,
                starts_at: None,
                ends_at: None,
                is_active: true,
            })
            .await
            .expect_err("ID tidak ada harus 404");

        assert!(matches!(err, AppError::NotFound(_)));
    }
}
